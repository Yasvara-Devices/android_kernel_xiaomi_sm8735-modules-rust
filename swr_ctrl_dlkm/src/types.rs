// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_soc_swr_mstr_ctrl_c_114_1_
pub const SWR_NOT_PRESENT: u32 = 0 as u32;
pub const SWR_ATTACHED_OK: u32 = 1 as u32;
pub const SWR_ALERT: u32 = 2 as u32;
pub const SWR_RESERVED: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_soc_swr_mstr_ctrl_c_121_1_
pub const MASTER_ID_WSA: u32 = 1 as u32;
pub const MASTER_ID_RX: u32 = 2 as u32;
pub const MASTER_ID_TX: u32 = 3 as u32;
pub const MASTER_ID_WSA2: u32 = 4 as u32;
pub const MASTER_ID_BT: u32 = 5 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_soc_swr_mstr_ctrl_c_129_1_
pub const ENABLE_PENDING: u32 = 0 as u32;
pub const DISABLE_PENDING: u32 = 1 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_soc_swr_mstr_ctrl_c_134_1_
pub const LPASS_HW_CORE: u32 = 0 as u32;
pub const LPASS_AUDIO_CORE: u32 = 1 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_soc_swr_mstr_ctrl_c_139_1_
pub const SWRM_WR_CHECK_AVAIL: u32 = 0 as u32;
pub const SWRM_RD_CHECK_AVAIL: u32 = 1 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum swrm_pm_state
pub const SWRM_PM_SLEEPABLE: u32 = 0 as u32;
pub const SWRM_PM_AWAKE: u32 = 1 as u32;
pub const SWRM_PM_ASLEEP: u32 = 2 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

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
pub struct __anon_rec_ce354f45e2cf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ce354f45e2cf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ce354f45e2cf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ce354f45e2cf>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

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
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 8],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_2: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_3: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_4: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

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

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_data {
    _pad_0: [u8; 56],
}
unsafe impl Sync for irq_data {}
const _: [(); 56] = [(); core::mem::size_of::<irq_data>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_data>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_domain {
    _pad_0: [u8; 176],
}
unsafe impl Sync for irq_domain {}
const _: [(); 176] = [(); core::mem::size_of::<irq_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_domain>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param {
    pub name: *const u8, // offset=0
    pub r#mod: *mut module, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub perm: u16, // offset=24
    pub level: i8, // offset=26
    pub flags: u8, // offset=27
    _pad_0: [u8; 4],
    pub arg: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for kernel_param {}
const _: [(); 40] = [(); core::mem::size_of::<kernel_param>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_param, name)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param, r#mod)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kernel_param, perm)];
const _: [(); 26] = [(); core::mem::offset_of!(kernel_param, level)];
const _: [(); 27] = [(); core::mem::offset_of!(kernel_param, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arg)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pm_qos_request {
    _pad_0: [u8; 48],
}
unsafe impl Sync for pm_qos_request {}
const _: [(); 48] = [(); core::mem::size_of::<pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<pm_qos_request>()];

// kernel-abi | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct port_params {
    pub si: u16, // offset=0
    pub off1: u8, // offset=2
    pub off2: u8, // offset=3
    pub hstart: u8, // offset=4
    pub hstop: u8, // offset=5
    pub wd_len: u8, // offset=6
    pub bp_mode: u8, // offset=7
    pub bgp_ctrl: u8, // offset=8
    pub lane_ctrl: u8, // offset=9
    pub dir: u8, // offset=10
    pub stream_type: u8, // offset=11
}
unsafe impl Sync for port_params {}
const _: [(); 12] = [(); core::mem::size_of::<port_params>()];
const _: [(); 2] = [(); core::mem::align_of::<port_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(port_params, si)];
const _: [(); 2] = [(); core::mem::offset_of!(port_params, off1)];
const _: [(); 3] = [(); core::mem::offset_of!(port_params, off2)];
const _: [(); 4] = [(); core::mem::offset_of!(port_params, hstart)];
const _: [(); 5] = [(); core::mem::offset_of!(port_params, hstop)];
const _: [(); 6] = [(); core::mem::offset_of!(port_params, wd_len)];
const _: [(); 7] = [(); core::mem::offset_of!(port_params, bp_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(port_params, bgp_ctrl)];
const _: [(); 9] = [(); core::mem::offset_of!(port_params, lane_ctrl)];
const _: [(); 10] = [(); core::mem::offset_of!(port_params, dir)];
const _: [(); 11] = [(); core::mem::offset_of!(port_params, stream_type)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 16],
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 64],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct resource {
    _pad_0: [u8; 64],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=8
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>, // offset=16
    pub bulk_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>, // offset=24
    pub clk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=32
    pub core_vote: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=40
    pub reg_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>, // offset=48
}
unsafe impl Sync for swr_ctrl_platform_data {}
const _: [(); 56] = [(); core::mem::size_of::<swr_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_ctrl_platform_data, read)];
const _: [(); 16] = [(); core::mem::offset_of!(swr_ctrl_platform_data, write)];
const _: [(); 24] = [(); core::mem::offset_of!(swr_ctrl_platform_data, bulk_write)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_ctrl_platform_data, clk)];
const _: [(); 40] = [(); core::mem::offset_of!(swr_ctrl_platform_data, core_vote)];
const _: [(); 48] = [(); core::mem::offset_of!(swr_ctrl_platform_data, reg_irq)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_dev_frame_config {
    pub pp: *mut swr_port_params, // offset=0
}
unsafe impl Sync for swr_dev_frame_config {}
const _: [(); 8] = [(); core::mem::size_of::<swr_dev_frame_config>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_dev_frame_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_dev_frame_config, pp)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_device {
    _pad_0: [u8; 48],
    pub dev_list: list_head, // offset=48
    pub dev_num: u8, // offset=64
    _pad_1: [u8; 831],
    pub addr: u64, // offset=896
    pub group_id: u8, // offset=904
    pub paging_support: bool, // offset=905
    _pad_2: [u8; 6],
    pub slave_irq: *mut irq_domain, // offset=912
    pub slave_irq_pending: bool, // offset=920
    pub clk_scale_initialized: bool, // offset=921
    _pad_3: [u8; 6],
}
unsafe impl Sync for swr_device {}
const _: [(); 928] = [(); core::mem::size_of::<swr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device>()];
const _: [(); 48] = [(); core::mem::offset_of!(swr_device, dev_list)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_device, dev_num)];
const _: [(); 896] = [(); core::mem::offset_of!(swr_device, addr)];
const _: [(); 904] = [(); core::mem::offset_of!(swr_device, group_id)];
const _: [(); 905] = [(); core::mem::offset_of!(swr_device, paging_support)];
const _: [(); 912] = [(); core::mem::offset_of!(swr_device, slave_irq)];
const _: [(); 920] = [(); core::mem::offset_of!(swr_device, slave_irq_pending)];
const _: [(); 921] = [(); core::mem::offset_of!(swr_device, clk_scale_initialized)];

// kernel-abi | clang sizeof=8400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_master {
    pub dev: device, // offset=0
    _pad_0: [u8; 48],
    pub devices: list_head, // offset=872
    _pad_1: [u8; 7409],
    pub num_port: u8, // offset=8297
    _pad_2: [u8; 1],
    pub gr_sid: u8, // offset=8299
    _pad_3: [u8; 4],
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
    pub port_en_mask: u16, // offset=8392
    _pad_4: [u8; 6],
}
unsafe impl Sync for swr_master {}
const _: [(); 8400] = [(); core::mem::size_of::<swr_master>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_master>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_master, dev)];
const _: [(); 872] = [(); core::mem::offset_of!(swr_master, devices)];
const _: [(); 8297] = [(); core::mem::offset_of!(swr_master, num_port)];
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
const _: [(); 8392] = [(); core::mem::offset_of!(swr_master, port_en_mask)];

// module-local | clang sizeof=20560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_mstr_ctrl {
    pub master: swr_master, // offset=0
    pub dev: *mut device, // offset=8400
    pub supplies: *mut resource, // offset=8408
    pub mclk: *mut clk, // offset=8416
    pub clk_ref_count: i32, // offset=8424
    _pad_0: [u8; 4],
    pub clk_off_complete: completion, // offset=8432
    pub reset: completion, // offset=8464
    pub broadcast: completion, // offset=8496
    pub clklock: mutex, // offset=8528
    pub iolock: mutex, // offset=8552
    pub devlock: mutex, // offset=8576
    pub mlock: mutex, // offset=8600
    pub reslock: mutex, // offset=8624
    pub pm_lock: mutex, // offset=8648
    pub irq_lock: mutex, // offset=8672
    pub runtime_lock: mutex, // offset=8696
    pub swrm_base_reg: u32, // offset=8720
    _pad_1: [u8; 4],
    pub swrm_dig_base: *mut u8, // offset=8728
    pub swrm_hctl_reg: *mut u8, // offset=8736
    pub rcmd_id: u8, // offset=8744
    pub wcmd_id: u8, // offset=8745
    pub cmd_id: u8, // offset=8746
    _pad_2: [u8; 1],
    pub master_id: u32, // offset=8748
    pub ee_val: u32, // offset=8752
    pub dynamic_port_map_supported: u32, // offset=8756
    pub handle: *mut core::ffi::c_void, // offset=8760
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=8768
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>, // offset=8776
    pub bulk_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>, // offset=8784
    pub clk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=8792
    pub core_vote: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=8800
    pub reg_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>, // offset=8808
    pub irq: i32, // offset=8816
    pub wake_irq: i32, // offset=8820
    pub version: i32, // offset=8824
    pub mclk_freq: i32, // offset=8828
    pub bus_clk: i32, // offset=8832
    pub num_dev: u32, // offset=8836
    pub slave_status: i32, // offset=8840
    _pad_3: [u8; 4],
    pub mport_cfg: [swrm_mports; 154], // offset=8848
    pub port_req_list: list_head, // offset=15008
    pub port_req_pending: u64, // offset=15024
    pub state: i32, // offset=15032
    _pad_4: [u8; 4],
    pub pdev: *mut platform_device, // offset=15040
    pub num_rx_chs: i32, // offset=15048
    pub num_cfg_devs: u8, // offset=15052
    _pad_5: [u8; 3],
    pub force_down_lock: mutex, // offset=15056
    pub force_down_state: i32, // offset=15080
    _pad_6: [u8; 4],
    pub event_notifier: notifier_block, // offset=15088
    pub dc_presence_work: work_struct, // offset=15112
    pub num_ports: u8, // offset=15144
    pub port_mapping: [[swrm_port_type; 8]; 14], // offset=15145
    _pad_7: [u8; 3],
    pub swr_irq: i32, // offset=15372
    pub clk_stop_mode0_supp: u32, // offset=15376
    _pad_8: [u8; 4],
    pub wakeup_work: work_struct, // offset=15384
    pub ipc_wakeup: u32, // offset=15416
    pub dev_up: bool, // offset=15420
    pub ipc_wakeup_triggered: bool, // offset=15421
    pub req_clk_switch: bool, // offset=15422
    _pad_9: [u8; 1],
    pub pm_qos_req: pm_qos_request, // offset=15424
    pub pm_state: u32, // offset=15472
    _pad_10: [u8; 4],
    pub pm_wq: wait_queue_head, // offset=15480
    pub wlock_holders: i32, // offset=15504
    pub intr_mask: u32, // offset=15508
    pub port_param: *mut *mut port_params, // offset=15512
    pub lpass_core_hw_vote: *mut clk, // offset=15520
    pub lpass_core_audio: *mut clk, // offset=15528
    pub num_usecase: u8, // offset=15536
    _pad_11: [u8; 3],
    pub swr_irq_wakeup_capable: u32, // offset=15540
    pub hw_core_clk_en: i32, // offset=15544
    pub aud_core_clk_en: i32, // offset=15548
    pub clk_src: i32, // offset=15552
    pub disable_div2_clk_switch: u32, // offset=15556
    pub rd_fifo_depth: u32, // offset=15560
    pub wr_fifo_depth: u32, // offset=15564
    pub num_auto_enum: u32, // offset=15568
    pub enable_slave_irq: bool, // offset=15572
    _pad_12: [u8; 3],
    pub is_always_on: u32, // offset=15576
    pub clk_stop_wakeup: bool, // offset=15580
    _pad_13: [u8; 3],
    pub pp: [[swr_port_params; 154]; 4], // offset=15584
    pub debugfs_swrm_dent: *mut dentry, // offset=20512
    pub debugfs_peek: *mut dentry, // offset=20520
    pub debugfs_poke: *mut dentry, // offset=20528
    pub debugfs_reg_dump: *mut dentry, // offset=20536
    pub read_data: u32, // offset=20544
    _pad_14: [u8; 4],
    pub swr_mstr_ctrl_proc_entry: *mut proc_dir_entry, // offset=20552
}
unsafe impl Sync for swr_mstr_ctrl {}
const _: [(); 20560] = [(); core::mem::size_of::<swr_mstr_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_mstr_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_mstr_ctrl, master)];
const _: [(); 8400] = [(); core::mem::offset_of!(swr_mstr_ctrl, dev)];
const _: [(); 8408] = [(); core::mem::offset_of!(swr_mstr_ctrl, supplies)];
const _: [(); 8416] = [(); core::mem::offset_of!(swr_mstr_ctrl, mclk)];
const _: [(); 8424] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk_ref_count)];
const _: [(); 8432] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk_off_complete)];
const _: [(); 8464] = [(); core::mem::offset_of!(swr_mstr_ctrl, reset)];
const _: [(); 8496] = [(); core::mem::offset_of!(swr_mstr_ctrl, broadcast)];
const _: [(); 8528] = [(); core::mem::offset_of!(swr_mstr_ctrl, clklock)];
const _: [(); 8552] = [(); core::mem::offset_of!(swr_mstr_ctrl, iolock)];
const _: [(); 8576] = [(); core::mem::offset_of!(swr_mstr_ctrl, devlock)];
const _: [(); 8600] = [(); core::mem::offset_of!(swr_mstr_ctrl, mlock)];
const _: [(); 8624] = [(); core::mem::offset_of!(swr_mstr_ctrl, reslock)];
const _: [(); 8648] = [(); core::mem::offset_of!(swr_mstr_ctrl, pm_lock)];
const _: [(); 8672] = [(); core::mem::offset_of!(swr_mstr_ctrl, irq_lock)];
const _: [(); 8696] = [(); core::mem::offset_of!(swr_mstr_ctrl, runtime_lock)];
const _: [(); 8720] = [(); core::mem::offset_of!(swr_mstr_ctrl, swrm_base_reg)];
const _: [(); 8728] = [(); core::mem::offset_of!(swr_mstr_ctrl, swrm_dig_base)];
const _: [(); 8736] = [(); core::mem::offset_of!(swr_mstr_ctrl, swrm_hctl_reg)];
const _: [(); 8744] = [(); core::mem::offset_of!(swr_mstr_ctrl, rcmd_id)];
const _: [(); 8745] = [(); core::mem::offset_of!(swr_mstr_ctrl, wcmd_id)];
const _: [(); 8746] = [(); core::mem::offset_of!(swr_mstr_ctrl, cmd_id)];
const _: [(); 8748] = [(); core::mem::offset_of!(swr_mstr_ctrl, master_id)];
const _: [(); 8752] = [(); core::mem::offset_of!(swr_mstr_ctrl, ee_val)];
const _: [(); 8756] = [(); core::mem::offset_of!(swr_mstr_ctrl, dynamic_port_map_supported)];
const _: [(); 8760] = [(); core::mem::offset_of!(swr_mstr_ctrl, handle)];
const _: [(); 8768] = [(); core::mem::offset_of!(swr_mstr_ctrl, read)];
const _: [(); 8776] = [(); core::mem::offset_of!(swr_mstr_ctrl, write)];
const _: [(); 8784] = [(); core::mem::offset_of!(swr_mstr_ctrl, bulk_write)];
const _: [(); 8792] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk)];
const _: [(); 8800] = [(); core::mem::offset_of!(swr_mstr_ctrl, core_vote)];
const _: [(); 8808] = [(); core::mem::offset_of!(swr_mstr_ctrl, reg_irq)];
const _: [(); 8816] = [(); core::mem::offset_of!(swr_mstr_ctrl, irq)];
const _: [(); 8820] = [(); core::mem::offset_of!(swr_mstr_ctrl, wake_irq)];
const _: [(); 8824] = [(); core::mem::offset_of!(swr_mstr_ctrl, version)];
const _: [(); 8828] = [(); core::mem::offset_of!(swr_mstr_ctrl, mclk_freq)];
const _: [(); 8832] = [(); core::mem::offset_of!(swr_mstr_ctrl, bus_clk)];
const _: [(); 8836] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_dev)];
const _: [(); 8840] = [(); core::mem::offset_of!(swr_mstr_ctrl, slave_status)];
const _: [(); 8848] = [(); core::mem::offset_of!(swr_mstr_ctrl, mport_cfg)];
const _: [(); 15008] = [(); core::mem::offset_of!(swr_mstr_ctrl, port_req_list)];
const _: [(); 15024] = [(); core::mem::offset_of!(swr_mstr_ctrl, port_req_pending)];
const _: [(); 15032] = [(); core::mem::offset_of!(swr_mstr_ctrl, state)];
const _: [(); 15040] = [(); core::mem::offset_of!(swr_mstr_ctrl, pdev)];
const _: [(); 15048] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_rx_chs)];
const _: [(); 15052] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_cfg_devs)];
const _: [(); 15056] = [(); core::mem::offset_of!(swr_mstr_ctrl, force_down_lock)];
const _: [(); 15080] = [(); core::mem::offset_of!(swr_mstr_ctrl, force_down_state)];
const _: [(); 15088] = [(); core::mem::offset_of!(swr_mstr_ctrl, event_notifier)];
const _: [(); 15112] = [(); core::mem::offset_of!(swr_mstr_ctrl, dc_presence_work)];
const _: [(); 15144] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_ports)];
const _: [(); 15145] = [(); core::mem::offset_of!(swr_mstr_ctrl, port_mapping)];
const _: [(); 15372] = [(); core::mem::offset_of!(swr_mstr_ctrl, swr_irq)];
const _: [(); 15376] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk_stop_mode0_supp)];
const _: [(); 15384] = [(); core::mem::offset_of!(swr_mstr_ctrl, wakeup_work)];
const _: [(); 15416] = [(); core::mem::offset_of!(swr_mstr_ctrl, ipc_wakeup)];
const _: [(); 15420] = [(); core::mem::offset_of!(swr_mstr_ctrl, dev_up)];
const _: [(); 15421] = [(); core::mem::offset_of!(swr_mstr_ctrl, ipc_wakeup_triggered)];
const _: [(); 15422] = [(); core::mem::offset_of!(swr_mstr_ctrl, req_clk_switch)];
const _: [(); 15424] = [(); core::mem::offset_of!(swr_mstr_ctrl, pm_qos_req)];
const _: [(); 15472] = [(); core::mem::offset_of!(swr_mstr_ctrl, pm_state)];
const _: [(); 15480] = [(); core::mem::offset_of!(swr_mstr_ctrl, pm_wq)];
const _: [(); 15504] = [(); core::mem::offset_of!(swr_mstr_ctrl, wlock_holders)];
const _: [(); 15508] = [(); core::mem::offset_of!(swr_mstr_ctrl, intr_mask)];
const _: [(); 15512] = [(); core::mem::offset_of!(swr_mstr_ctrl, port_param)];
const _: [(); 15520] = [(); core::mem::offset_of!(swr_mstr_ctrl, lpass_core_hw_vote)];
const _: [(); 15528] = [(); core::mem::offset_of!(swr_mstr_ctrl, lpass_core_audio)];
const _: [(); 15536] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_usecase)];
const _: [(); 15540] = [(); core::mem::offset_of!(swr_mstr_ctrl, swr_irq_wakeup_capable)];
const _: [(); 15544] = [(); core::mem::offset_of!(swr_mstr_ctrl, hw_core_clk_en)];
const _: [(); 15548] = [(); core::mem::offset_of!(swr_mstr_ctrl, aud_core_clk_en)];
const _: [(); 15552] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk_src)];
const _: [(); 15556] = [(); core::mem::offset_of!(swr_mstr_ctrl, disable_div2_clk_switch)];
const _: [(); 15560] = [(); core::mem::offset_of!(swr_mstr_ctrl, rd_fifo_depth)];
const _: [(); 15564] = [(); core::mem::offset_of!(swr_mstr_ctrl, wr_fifo_depth)];
const _: [(); 15568] = [(); core::mem::offset_of!(swr_mstr_ctrl, num_auto_enum)];
const _: [(); 15572] = [(); core::mem::offset_of!(swr_mstr_ctrl, enable_slave_irq)];
const _: [(); 15576] = [(); core::mem::offset_of!(swr_mstr_ctrl, is_always_on)];
const _: [(); 15580] = [(); core::mem::offset_of!(swr_mstr_ctrl, clk_stop_wakeup)];
const _: [(); 15584] = [(); core::mem::offset_of!(swr_mstr_ctrl, pp)];
const _: [(); 20512] = [(); core::mem::offset_of!(swr_mstr_ctrl, debugfs_swrm_dent)];
const _: [(); 20520] = [(); core::mem::offset_of!(swr_mstr_ctrl, debugfs_peek)];
const _: [(); 20528] = [(); core::mem::offset_of!(swr_mstr_ctrl, debugfs_poke)];
const _: [(); 20536] = [(); core::mem::offset_of!(swr_mstr_ctrl, debugfs_reg_dump)];
const _: [(); 20544] = [(); core::mem::offset_of!(swr_mstr_ctrl, read_data)];
const _: [(); 20552] = [(); core::mem::offset_of!(swr_mstr_ctrl, swr_mstr_ctrl_proc_entry)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_port_info {
    pub dev_num: u8, // offset=0
    _pad_0: [u8; 1],
    pub slave_port_id: u8, // offset=2
    pub offset1: u8, // offset=3
    pub offset2: u8, // offset=4
    _pad_1: [u8; 1],
    pub sinterval: u16, // offset=6
    pub list: list_head, // offset=8
    pub master_port_id: u8, // offset=24
    pub hstart: u8, // offset=25
    pub hstop: u8, // offset=26
    pub blk_grp_count: u8, // offset=27
    pub blk_pack_mode: u8, // offset=28
    pub word_length: u8, // offset=29
    pub lane_ctrl: u8, // offset=30
    pub ch_en: u8, // offset=31
    pub req_ch: u8, // offset=32
    pub num_ch: u8, // offset=33
    _pad_2: [u8; 2],
    pub ch_rate: u32, // offset=36
    pub req_ch_rate: u32, // offset=40
    _pad_3: [u8; 4],
}
unsafe impl Sync for swr_port_info {}
const _: [(); 48] = [(); core::mem::size_of::<swr_port_info>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_port_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_port_info, dev_num)];
const _: [(); 2] = [(); core::mem::offset_of!(swr_port_info, slave_port_id)];
const _: [(); 3] = [(); core::mem::offset_of!(swr_port_info, offset1)];
const _: [(); 4] = [(); core::mem::offset_of!(swr_port_info, offset2)];
const _: [(); 6] = [(); core::mem::offset_of!(swr_port_info, sinterval)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_port_info, list)];
const _: [(); 24] = [(); core::mem::offset_of!(swr_port_info, master_port_id)];
const _: [(); 25] = [(); core::mem::offset_of!(swr_port_info, hstart)];
const _: [(); 26] = [(); core::mem::offset_of!(swr_port_info, hstop)];
const _: [(); 27] = [(); core::mem::offset_of!(swr_port_info, blk_grp_count)];
const _: [(); 28] = [(); core::mem::offset_of!(swr_port_info, blk_pack_mode)];
const _: [(); 29] = [(); core::mem::offset_of!(swr_port_info, word_length)];
const _: [(); 30] = [(); core::mem::offset_of!(swr_port_info, lane_ctrl)];
const _: [(); 31] = [(); core::mem::offset_of!(swr_port_info, ch_en)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_port_info, req_ch)];
const _: [(); 33] = [(); core::mem::offset_of!(swr_port_info, num_ch)];
const _: [(); 36] = [(); core::mem::offset_of!(swr_port_info, ch_rate)];
const _: [(); 40] = [(); core::mem::offset_of!(swr_port_info, req_ch_rate)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_port_params {
    pub offset1: u32, // offset=0
    pub lane_ctrl: u32, // offset=4
}
unsafe impl Sync for swr_port_params {}
const _: [(); 8] = [(); core::mem::size_of::<swr_port_params>()];
const _: [(); 4] = [(); core::mem::align_of::<swr_port_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_port_params, offset1)];
const _: [(); 4] = [(); core::mem::offset_of!(swr_port_params, lane_ctrl)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swrm_mports {
    pub port_req_list: list_head, // offset=0
    pub port_en: bool, // offset=16
    pub ch_en: u8, // offset=17
    pub req_ch: u8, // offset=18
    pub offset1: u8, // offset=19
    pub offset2: u8, // offset=20
    _pad_0: [u8; 1],
    pub sinterval: u16, // offset=22
    pub hstart: u8, // offset=24
    pub hstop: u8, // offset=25
    pub blk_grp_count: u8, // offset=26
    pub blk_pack_mode: u8, // offset=27
    pub word_length: u8, // offset=28
    pub lane_ctrl: u8, // offset=29
    pub dir: u8, // offset=30
    pub stream_type: u8, // offset=31
    pub ch_rate: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for swrm_mports {}
const _: [(); 40] = [(); core::mem::size_of::<swrm_mports>()];
const _: [(); 8] = [(); core::mem::align_of::<swrm_mports>()];
const _: [(); 0] = [(); core::mem::offset_of!(swrm_mports, port_req_list)];
const _: [(); 16] = [(); core::mem::offset_of!(swrm_mports, port_en)];
const _: [(); 17] = [(); core::mem::offset_of!(swrm_mports, ch_en)];
const _: [(); 18] = [(); core::mem::offset_of!(swrm_mports, req_ch)];
const _: [(); 19] = [(); core::mem::offset_of!(swrm_mports, offset1)];
const _: [(); 20] = [(); core::mem::offset_of!(swrm_mports, offset2)];
const _: [(); 22] = [(); core::mem::offset_of!(swrm_mports, sinterval)];
const _: [(); 24] = [(); core::mem::offset_of!(swrm_mports, hstart)];
const _: [(); 25] = [(); core::mem::offset_of!(swrm_mports, hstop)];
const _: [(); 26] = [(); core::mem::offset_of!(swrm_mports, blk_grp_count)];
const _: [(); 27] = [(); core::mem::offset_of!(swrm_mports, blk_pack_mode)];
const _: [(); 28] = [(); core::mem::offset_of!(swrm_mports, word_length)];
const _: [(); 29] = [(); core::mem::offset_of!(swrm_mports, lane_ctrl)];
const _: [(); 30] = [(); core::mem::offset_of!(swrm_mports, dir)];
const _: [(); 31] = [(); core::mem::offset_of!(swrm_mports, stream_type)];
const _: [(); 32] = [(); core::mem::offset_of!(swrm_mports, ch_rate)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swrm_port_config {
    pub size: u32, // offset=0
    pub uc: u32, // offset=4
    pub params: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for swrm_port_config {}
const _: [(); 16] = [(); core::mem::size_of::<swrm_port_config>()];
const _: [(); 8] = [(); core::mem::align_of::<swrm_port_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(swrm_port_config, size)];
const _: [(); 4] = [(); core::mem::offset_of!(swrm_port_config, uc)];
const _: [(); 8] = [(); core::mem::offset_of!(swrm_port_config, params)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swrm_port_type {
    pub port_type: u8, // offset=0
    pub ch_mask: u8, // offset=1
}
unsafe impl Sync for swrm_port_type {}
const _: [(); 2] = [(); core::mem::size_of::<swrm_port_type>()];
const _: [(); 1] = [(); core::mem::align_of::<swrm_port_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(swrm_port_type, port_type)];
const _: [(); 1] = [(); core::mem::offset_of!(swrm_port_type, ch_mask)];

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

