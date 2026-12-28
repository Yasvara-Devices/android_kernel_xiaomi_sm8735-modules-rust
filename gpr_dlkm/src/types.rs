// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gpr_subsys_state
pub const GPR_SUBSYS_DOWN: u32 = 0 as u32;
pub const GPR_SUBSYS_UP: u32 = 1 as u32;
pub const GPR_SUBSYS_LOADED: u32 = 2 as u32;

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_notifier_cb_data {
    _pad_0: [u8; 4],
    pub domain: i32, // offset=4
}
unsafe impl Sync for audio_notifier_cb_data {}
const _: [(); 8] = [(); core::mem::size_of::<audio_notifier_cb_data>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_notifier_cb_data>()];
const _: [(); 4] = [(); core::mem::offset_of!(audio_notifier_cb_data, domain)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_type {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub r#match: Option<unsafe extern "C" fn(*mut device, *const device_driver) -> i32>, // offset=40
    pub uevent: Option<unsafe extern "C" fn(*const device, *mut kobj_uevent_env) -> i32>, // offset=48
    pub probe: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut device)>, // offset=72
    _pad_2: [u8; 88],
}
unsafe impl Sync for bus_type {}
const _: [(); 168] = [(); core::mem::size_of::<bus_type>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_type, name)];
const _: [(); 40] = [(); core::mem::offset_of!(bus_type, r#match)];
const _: [(); 48] = [(); core::mem::offset_of!(bus_type, uevent)];
const _: [(); 56] = [(); core::mem::offset_of!(bus_type, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(bus_type, remove)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 24],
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
    pub owner: *mut module, // offset=16
    _pad_0: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(device_driver, bus)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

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

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr {
    pub ch: *mut rpmsg_endpoint, // offset=0
    pub dev: *mut device, // offset=8
    pub gpr_lock: spinlock, // offset=16
    pub is_initial_boot: bool, // offset=20
    _pad_0: [u8; 3],
    pub svcs_lock: spinlock, // offset=24
    _pad_1: [u8; 4],
    pub svcs_idr: idr, // offset=32
    pub dest_domain_id: i32, // offset=56
    _pad_2: [u8; 4],
    pub notifier_reg_work: work_struct, // offset=64
    pub wsource: *mut wakeup_source, // offset=96
}
unsafe impl Sync for gpr {}
const _: [(); 104] = [(); core::mem::size_of::<gpr>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr, ch)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr, gpr_lock)];
const _: [(); 20] = [(); core::mem::offset_of!(gpr, is_initial_boot)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr, svcs_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(gpr, svcs_idr)];
const _: [(); 56] = [(); core::mem::offset_of!(gpr, dest_domain_id)];
const _: [(); 64] = [(); core::mem::offset_of!(gpr, notifier_reg_work)];
const _: [(); 96] = [(); core::mem::offset_of!(gpr, wsource)];

// kernel-abi | clang sizeof=888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_device {
    pub dev: device, // offset=0
    pub svc_id: u16, // offset=824
    pub domain_id: u16, // offset=826
    pub version: u32, // offset=828
    pub name: [u8; 32], // offset=832
    pub lock: spinlock, // offset=864
    _pad_0: [u8; 20],
}
unsafe impl Sync for gpr_device {}
const _: [(); 888] = [(); core::mem::size_of::<gpr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(gpr_device, svc_id)];
const _: [(); 826] = [(); core::mem::offset_of!(gpr_device, domain_id)];
const _: [(); 828] = [(); core::mem::offset_of!(gpr_device, version)];
const _: [(); 832] = [(); core::mem::offset_of!(gpr_device, name)];
const _: [(); 864] = [(); core::mem::offset_of!(gpr_device, lock)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gpr_device_id {
    pub name: [u8; 32], // offset=0
    pub domain_id: u32, // offset=32
    pub svc_id: u32, // offset=36
    pub svc_version: u32, // offset=40
    _pad_0: [u8; 12],
}
unsafe impl Sync for gpr_device_id {}
const _: [(); 56] = [(); core::mem::size_of::<gpr_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_device_id, name)];
const _: [(); 32] = [(); core::mem::offset_of!(gpr_device_id, domain_id)];
const _: [(); 36] = [(); core::mem::offset_of!(gpr_device_id, svc_id)];
const _: [(); 40] = [(); core::mem::offset_of!(gpr_device_id, svc_version)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut gpr_device, *mut core::ffi::c_void) -> i32>, // offset=16
    pub driver: device_driver, // offset=24
    pub id_table: *const gpr_device_id, // offset=176
}
unsafe impl Sync for gpr_driver {}
const _: [(); 184] = [(); core::mem::size_of::<gpr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_driver, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr_driver, driver)];
const _: [(); 176] = [(); core::mem::offset_of!(gpr_driver, id_table)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gpr_hdr {
    pub header: u32, // offset=0
    pub dst_domain_id: u8, // offset=4
    _pad_0: [u8; 7],
    pub dst_port: u32, // offset=12
    _pad_1: [u8; 4],
    pub opcode: u32, // offset=20
}
unsafe impl Sync for gpr_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_hdr, header)];
const _: [(); 4] = [(); core::mem::offset_of!(gpr_hdr, dst_domain_id)];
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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_q6 {
    pub q6_state: atomic_t, // offset=0
    pub modem_state: atomic_t, // offset=4
    pub lock: mutex, // offset=8
}
unsafe impl Sync for gpr_q6 {}
const _: [(); 32] = [(); core::mem::size_of::<gpr_q6>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_q6>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_q6, q6_state)];
const _: [(); 4] = [(); core::mem::offset_of!(gpr_q6, modem_state)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_q6, lock)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct idr {
    _pad_0: [u8; 24],
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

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

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 48],
    pub ept: *mut rpmsg_endpoint, // offset=872
    _pad_1: [u8; 16],
}
unsafe impl Sync for rpmsg_device {}
const _: [(); 896] = [(); core::mem::size_of::<rpmsg_device>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device, dev)];
const _: [(); 872] = [(); core::mem::offset_of!(rpmsg_device, ept)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_driver {
    pub drv: device_driver, // offset=0
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut rpmsg_device) -> i32>, // offset=160
    pub remove: Option<unsafe extern "C" fn(*mut rpmsg_device)>, // offset=168
    pub callback: Option<unsafe extern "C" fn(*mut rpmsg_device, *mut core::ffi::c_void, i32, *mut core::ffi::c_void, u32) -> i32>, // offset=176
    _pad_1: [u8; 8],
}
unsafe impl Sync for rpmsg_driver {}
const _: [(); 192] = [(); core::mem::size_of::<rpmsg_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_driver, drv)];
const _: [(); 160] = [(); core::mem::offset_of!(rpmsg_driver, probe)];
const _: [(); 168] = [(); core::mem::offset_of!(rpmsg_driver, remove)];
const _: [(); 176] = [(); core::mem::offset_of!(rpmsg_driver, callback)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rpmsg_endpoint {
    _pad_0: [u8; 80],
}
unsafe impl Sync for rpmsg_endpoint {}
const _: [(); 80] = [(); core::mem::size_of::<rpmsg_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_endpoint>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_ops {
    _pad_0: [u8; 8],
    pub disable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for snd_event_ops {}
const _: [(); 16] = [(); core::mem::size_of::<snd_event_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_ops, disable)];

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

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 192],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];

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

