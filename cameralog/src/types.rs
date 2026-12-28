// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __kfifo {
    pub r#in: u32, // offset=0
    pub out: u32, // offset=4
    pub mask: u32, // offset=8
    _pad_0: [u8; 12],
}
unsafe impl Sync for __kfifo {}
const _: [(); 24] = [(); core::mem::size_of::<__kfifo>()];
const _: [(); 8] = [(); core::mem::align_of::<__kfifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(__kfifo, r#in)];
const _: [(); 4] = [(); core::mem::offset_of!(__kfifo, out)];
const _: [(); 8] = [(); core::mem::offset_of!(__kfifo, mask)];

// module-local | clang sizeof=1032 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct camlog_dev {
    pub writer_uid: u32, // offset=0
    pub writer_pid: i32, // offset=4
    pub m_camlog_message: [u8; 1024], // offset=8
}
unsafe impl Sync for camlog_dev {}
const _: [(); 1032] = [(); core::mem::size_of::<camlog_dev>()];
const _: [(); 4] = [(); core::mem::align_of::<camlog_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(camlog_dev, writer_uid)];
const _: [(); 4] = [(); core::mem::offset_of!(camlog_dev, writer_pid)];
const _: [(); 8] = [(); core::mem::offset_of!(camlog_dev, m_camlog_message)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cred {
    _pad_0: [u8; 8],
    pub uid: kuid_t, // offset=8
    _pad_1: [u8; 172],
}
unsafe impl Sync for cred {}
const _: [(); 184] = [(); core::mem::size_of::<cred>()];
const _: [(); 8] = [(); core::mem::align_of::<cred>()];
const _: [(); 8] = [(); core::mem::offset_of!(cred, uid)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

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
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 32],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=72
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_2: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_4: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 72] = [(); core::mem::offset_of!(file_operations, poll)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kfifo {
    pub kfifo: __kfifo, // offset=0
}
unsafe impl Sync for kfifo {}
const _: [(); 24] = [(); core::mem::size_of::<kfifo>()];
const _: [(); 8] = [(); core::mem::align_of::<kfifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(kfifo, kfifo)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kuid_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kuid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kuid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kuid_t>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1800],
    pub cred: *const cred, // offset=1800
    _pad_1: [u8; 2160],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1800] = [(); core::mem::offset_of!(task_struct, cred)];

// kernel-abi | clang sizeof=960 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct user_namespace {
    _pad_0: [u8; 960],
}
unsafe impl Sync for user_namespace {}
const _: [(); 960] = [(); core::mem::size_of::<user_namespace>()];
const _: [(); 64] = [(); core::mem::align_of::<user_namespace>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

