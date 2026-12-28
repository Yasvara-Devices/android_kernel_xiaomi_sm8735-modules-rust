// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct dev_comm_data {
    pub opt: u32, // offset=0
    pub param_id: u32, // offset=4
    pub payload_size: u32, // offset=8
    pub reserve: u32, // offset=12
    pub payload: [u8; 0], // offset=16
}
unsafe impl Sync for dev_comm_data {}
const _: [(); 16] = [(); core::mem::size_of::<dev_comm_data>()];
const _: [(); 1] = [(); core::mem::align_of::<dev_comm_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_comm_data, opt)];
const _: [(); 4] = [(); core::mem::offset_of!(dev_comm_data, param_id)];
const _: [(); 8] = [(); core::mem::offset_of!(dev_comm_data, payload_size)];
const _: [(); 12] = [(); core::mem::offset_of!(dev_comm_data, reserve)];
const _: [(); 16] = [(); core::mem::offset_of!(dev_comm_data, payload)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 72],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_1: [u8; 8],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct miscdevice {
    pub minor: i32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub fops: *const file_operations, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for miscdevice {}
const _: [(); 80] = [(); core::mem::size_of::<miscdevice>()];
const _: [(); 8] = [(); core::mem::align_of::<miscdevice>()];
const _: [(); 0] = [(); core::mem::offset_of!(miscdevice, minor)];
const _: [(); 8] = [(); core::mem::offset_of!(miscdevice, name)];
const _: [(); 16] = [(); core::mem::offset_of!(miscdevice, fops)];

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

// module-local | clang sizeof=1032 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct myqueue {
    pub data: [u8; 1024], // offset=0
    pub len: u32, // offset=1024
    pub flag: bool, // offset=1028
    _pad_0: [u8; 3],
}
unsafe impl Sync for myqueue {}
const _: [(); 1032] = [(); core::mem::size_of::<myqueue>()];
const _: [(); 4] = [(); core::mem::align_of::<myqueue>()];
const _: [(); 0] = [(); core::mem::offset_of!(myqueue, data)];
const _: [(); 1024] = [(); core::mem::offset_of!(myqueue, len)];
const _: [(); 1028] = [(); core::mem::offset_of!(myqueue, flag)];

// module-local | clang sizeof=10376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sipa_sync_t {
    pub q: [myqueue; 10], // offset=0
    pub tail: u8, // offset=10320
    pub head: u8, // offset=10321
    pub k: u8, // offset=10322
    _pad_0: [u8; 5],
    pub wq: wait_queue_head, // offset=10328
    pub lock: mutex, // offset=10352
}
unsafe impl Sync for sipa_sync_t {}
const _: [(); 10376] = [(); core::mem::size_of::<sipa_sync_t>()];
const _: [(); 8] = [(); core::mem::align_of::<sipa_sync_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(sipa_sync_t, q)];
const _: [(); 10320] = [(); core::mem::offset_of!(sipa_sync_t, tail)];
const _: [(); 10321] = [(); core::mem::offset_of!(sipa_sync_t, head)];
const _: [(); 10322] = [(); core::mem::offset_of!(sipa_sync_t, k)];
const _: [(); 10328] = [(); core::mem::offset_of!(sipa_sync_t, wq)];
const _: [(); 10352] = [(); core::mem::offset_of!(sipa_sync_t, lock)];

// module-local | clang sizeof=41504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sipa_turning_t {
    pub toolup: sipa_sync_t, // offset=0
    pub tooldown: sipa_sync_t, // offset=10376
    pub cmdup: sipa_sync_t, // offset=20752
    pub cmddown: sipa_sync_t, // offset=31128
}
unsafe impl Sync for sipa_turning_t {}
const _: [(); 41504] = [(); core::mem::size_of::<sipa_turning_t>()];
const _: [(); 8] = [(); core::mem::align_of::<sipa_turning_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(sipa_turning_t, toolup)];
const _: [(); 10376] = [(); core::mem::offset_of!(sipa_turning_t, tooldown)];
const _: [(); 20752] = [(); core::mem::offset_of!(sipa_turning_t, cmdup)];
const _: [(); 31128] = [(); core::mem::offset_of!(sipa_turning_t, cmddown)];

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

