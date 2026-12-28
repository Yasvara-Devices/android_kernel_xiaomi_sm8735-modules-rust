// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum rmnet_ctl_log_lvl
pub const RMNET_CTL_LOG_CRIT: u32 = 0 as u32;
pub const RMNET_CTL_LOG_ERR: u32 = 1 as u32;
pub const RMNET_CTL_LOG_INFO: u32 = 2 as u32;
pub const RMNET_CTL_LOG_DEBUG: u32 = 3 as u32;

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_228f2ae92314 {
    pub __val: *mut rmnet_ctl_client,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_228f2ae92314 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_228f2ae92314>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_228f2ae92314>()];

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

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_cf91bb2a3df7 {
    pub __val: *mut rmnet_ctl_dev,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_cf91bb2a3df7 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_cf91bb2a3df7>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_cf91bb2a3df7>()];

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

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub protocol: u16,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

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

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_client {
    pub hooks: rmnet_ctl_client_hooks, // offset=0
}
unsafe impl Sync for rmnet_ctl_client {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_ctl_client>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_client, hooks)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_client_hooks {
    pub ctl_dl_client_hook: Option<unsafe extern "C" fn(*mut sk_buff)>, // offset=0
}
unsafe impl Sync for rmnet_ctl_client_hooks {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_ctl_client_hooks>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_client_hooks>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_client_hooks, ctl_dl_client_hook)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_client_if {
    pub reg: Option<unsafe extern "C" fn(*mut rmnet_ctl_client_hooks) -> *mut core::ffi::c_void>, // offset=0
    pub dereg: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
    pub send: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> i32>, // offset=16
    pub log: Option<unsafe extern "C" fn(u32, *const u8, i32, *const core::ffi::c_void, u32)>, // offset=24
}
unsafe impl Sync for rmnet_ctl_client_if {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_ctl_client_if>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_client_if>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_client_if, reg)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ctl_client_if, dereg)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ctl_client_if, send)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ctl_client_if, log)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_dev {
    pub xmit: Option<unsafe extern "C" fn(*mut rmnet_ctl_dev, *mut sk_buff) -> i32>, // offset=0
    pub stats: rmnet_ctl_stats, // offset=8
}
unsafe impl Sync for rmnet_ctl_dev {}
const _: [(); 48] = [(); core::mem::size_of::<rmnet_ctl_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_dev, xmit)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ctl_dev, stats)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_endpoint {
    pub dev: *mut rmnet_ctl_dev, // offset=0
    pub client: *mut rmnet_ctl_client, // offset=8
    pub dbgfs_dir: *mut dentry, // offset=16
    pub dbgfs_loglvl: *mut dentry, // offset=24
    pub ipc_log: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for rmnet_ctl_endpoint {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_ctl_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_endpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_endpoint, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ctl_endpoint, client)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ctl_endpoint, dbgfs_dir)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ctl_endpoint, dbgfs_loglvl)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_ctl_endpoint, ipc_log)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_ipa_dev {
    pub dev: rmnet_ctl_dev, // offset=0
    pub rx_lock: spinlock, // offset=48
    pub tx_lock: spinlock, // offset=52
}
unsafe impl Sync for rmnet_ctl_ipa_dev {}
const _: [(); 56] = [(); core::mem::size_of::<rmnet_ctl_ipa_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_ipa_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_ipa_dev, dev)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_ctl_ipa_dev, rx_lock)];
const _: [(); 52] = [(); core::mem::offset_of!(rmnet_ctl_ipa_dev, tx_lock)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_ctl_stats {
    pub rx_pkts: u64, // offset=0
    pub rx_err: u64, // offset=8
    pub tx_pkts: u64, // offset=16
    pub tx_err: u64, // offset=24
    pub tx_complete: u64, // offset=32
}
unsafe impl Sync for rmnet_ctl_stats {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_ctl_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_ctl_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_ctl_stats, rx_pkts)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_ctl_stats, rx_err)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_ctl_stats, tx_pkts)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_ctl_stats, tx_err)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_ctl_stats, tx_complete)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 112],
    pub len: u32, // offset=112
    _pad_1: [u8; 60],
    pub protocol: u16, // offset=176
    _pad_2: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_3: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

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

