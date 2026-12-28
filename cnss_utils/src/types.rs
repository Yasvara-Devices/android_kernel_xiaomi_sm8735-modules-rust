// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum cnss_status_type
pub const CNSS_UTILS_FMD_STATUS: u32 = 0 as u32;
pub const CNSS_UTILS_MAX_STATUS_TYPE: u32 = 1 as u32;

// enum cnss_utils_cc_src
pub const CNSS_UTILS_SOURCE_CORE: u32 = 0 as u32;
pub const CNSS_UTILS_SOURCE_11D: u32 = 1 as u32;
pub const CNSS_UTILS_SOURCE_USER: u32 = 2 as u32;

// enum cnss_utils_device_type
pub const CNSS_UNSUPPORETD_DEVICE_TYPE: i32 = -1 as i32;
pub const CNSS_HMT_DEVICE_TYPE: i32 = 0 as i32;
pub const CNSS_HSP_DEVICE_TYPE: i32 = 1 as i32;

// enum mac_type
pub const CNSS_MAC_PROVISIONED: u32 = 0 as u32;
pub const CNSS_MAC_DERIVED: u32 = 1 as u32;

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dfs_nol_info {
    pub dfs_nol_info: *mut core::ffi::c_void, // offset=0
    pub dfs_nol_info_len: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for cnss_dfs_nol_info {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_dfs_nol_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_dfs_nol_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dfs_nol_info, dfs_nol_info)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dfs_nol_info, dfs_nol_info_len)];

// module-local | clang sizeof=316 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_unsafe_channel_list {
    pub unsafe_ch_count: u16, // offset=0
    pub unsafe_ch_list: [u16; 157], // offset=2
}
unsafe impl Sync for cnss_unsafe_channel_list {}
const _: [(); 316] = [(); core::mem::size_of::<cnss_unsafe_channel_list>()];
const _: [(); 2] = [(); core::mem::align_of::<cnss_unsafe_channel_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_unsafe_channel_list, unsafe_ch_count)];
const _: [(); 2] = [(); core::mem::offset_of!(cnss_unsafe_channel_list, unsafe_ch_list)];

// module-local | clang sizeof=520 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_utils_priv {
    pub unsafe_channel_list: cnss_unsafe_channel_list, // offset=0
    _pad_0: [u8; 4],
    pub dfs_nol_info: cnss_dfs_nol_info, // offset=320
    pub unsafe_channel_list_lock: mutex, // offset=336
    pub dfs_nol_info_lock: spinlock, // offset=360
    pub driver_load_cnt: i32, // offset=364
    pub wlan_mac_addr: cnss_wlan_mac_addr, // offset=368
    pub wlan_der_mac_addr: cnss_wlan_mac_addr, // offset=396
    pub cc_source: u32, // offset=424
    _pad_1: [u8; 4],
    pub root_dentry: *mut dentry, // offset=432
    pub cnss_device_id_lock: mutex, // offset=440
    pub notifier_ctx: [cnss_utils_status_notifier; 1], // offset=464
    pub cnss_device_type: i32, // offset=504
    pub smem_mailbox_initialized: bool, // offset=508
    _pad_2: [u8; 3],
    pub smem_mailbox_id: i32, // offset=512
    _pad_3: [u8; 4],
}
unsafe impl Sync for cnss_utils_priv {}
const _: [(); 520] = [(); core::mem::size_of::<cnss_utils_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_utils_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_utils_priv, unsafe_channel_list)];
const _: [(); 320] = [(); core::mem::offset_of!(cnss_utils_priv, dfs_nol_info)];
const _: [(); 336] = [(); core::mem::offset_of!(cnss_utils_priv, unsafe_channel_list_lock)];
const _: [(); 360] = [(); core::mem::offset_of!(cnss_utils_priv, dfs_nol_info_lock)];
const _: [(); 364] = [(); core::mem::offset_of!(cnss_utils_priv, driver_load_cnt)];
const _: [(); 368] = [(); core::mem::offset_of!(cnss_utils_priv, wlan_mac_addr)];
const _: [(); 396] = [(); core::mem::offset_of!(cnss_utils_priv, wlan_der_mac_addr)];
const _: [(); 424] = [(); core::mem::offset_of!(cnss_utils_priv, cc_source)];
const _: [(); 432] = [(); core::mem::offset_of!(cnss_utils_priv, root_dentry)];
const _: [(); 440] = [(); core::mem::offset_of!(cnss_utils_priv, cnss_device_id_lock)];
const _: [(); 464] = [(); core::mem::offset_of!(cnss_utils_priv, notifier_ctx)];
const _: [(); 504] = [(); core::mem::offset_of!(cnss_utils_priv, cnss_device_type)];
const _: [(); 508] = [(); core::mem::offset_of!(cnss_utils_priv, smem_mailbox_initialized)];
const _: [(); 512] = [(); core::mem::offset_of!(cnss_utils_priv, smem_mailbox_id)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_utils_status_notifier {
    pub status_update_cb: [Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>; 2], // offset=0
    pub cb_ctx: [*mut core::ffi::c_void; 2], // offset=16
    pub num_user: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_utils_status_notifier {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_utils_status_notifier>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_utils_status_notifier>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_utils_status_notifier, status_update_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_utils_status_notifier, cb_ctx)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_utils_status_notifier, num_user)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_mac_addr {
    pub mac_addr: [[u8; 6]; 4], // offset=0
    pub no_of_mac_addr_set: u32, // offset=24
}
unsafe impl Sync for cnss_wlan_mac_addr {}
const _: [(); 28] = [(); core::mem::size_of::<cnss_wlan_mac_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_wlan_mac_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wlan_mac_addr, mac_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_wlan_mac_addr, no_of_mac_addr_set)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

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
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(file_operations, llseek)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

