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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    _pad_1: [u8; 32],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence {
    _pad_0: [u8; 32],
    pub context: u64, // offset=32
    pub seqno: u64, // offset=40
    pub flags: u64, // offset=48
    _pad_1: [u8; 8],
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];
const _: [(); 32] = [(); core::mem::offset_of!(dma_fence, context)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence, seqno)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_fence, flags)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_array {
    pub base: dma_fence, // offset=0
    pub num_fences: u32, // offset=64
    pub num_pending: atomic_t, // offset=68
    pub fences: *mut *mut dma_fence, // offset=72
    _pad_0: [u8; 32],
}
unsafe impl Sync for dma_fence_array {}
const _: [(); 112] = [(); core::mem::size_of::<dma_fence_array>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_array, base)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_fence_array, num_fences)];
const _: [(); 68] = [(); core::mem::offset_of!(dma_fence_array, num_pending)];
const _: [(); 72] = [(); core::mem::offset_of!(dma_fence_array, fences)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_ops {
    pub get_driver_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=0
    pub get_timeline_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=8
    _pad_0: [u8; 40],
}
unsafe impl Sync for dma_fence_ops {}
const _: [(); 56] = [(); core::mem::size_of::<dma_fence_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_ops, get_driver_name)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_fence_ops, get_timeline_name)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dummy_spec_fence {
    pub fence: dma_fence, // offset=0
    pub lock: spinlock, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for dummy_spec_fence {}
const _: [(); 72] = [(); core::mem::size_of::<dummy_spec_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dummy_spec_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(dummy_spec_fence, fence)];
const _: [(); 64] = [(); core::mem::offset_of!(dummy_spec_fence, lock)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fence_array_node {
    pub fence_array: *mut dma_fence_array, // offset=0
    pub list: list_head, // offset=8
}
unsafe impl Sync for fence_array_node {}
const _: [(); 24] = [(); core::mem::size_of::<fence_array_node>()];
const _: [(); 8] = [(); core::mem::align_of::<fence_array_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(fence_array_node, fence_array)];
const _: [(); 8] = [(); core::mem::offset_of!(fence_array_node, list)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fence_bind_data {
    pub out_bind_fd: u32, // offset=0
    _pad_0: [u8; 4],
    pub fds: u64, // offset=8
}
unsafe impl Sync for fence_bind_data {}
const _: [(); 16] = [(); core::mem::size_of::<fence_bind_data>()];
const _: [(); 8] = [(); core::mem::align_of::<fence_bind_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fence_bind_data, out_bind_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fence_bind_data, fds)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fence_create_data {
    pub num_fences: u32, // offset=0
    pub flags: u32, // offset=4
    pub out_bind_fd: u32, // offset=8
}
unsafe impl Sync for fence_create_data {}
const _: [(); 12] = [(); core::mem::size_of::<fence_create_data>()];
const _: [(); 4] = [(); core::mem::align_of::<fence_create_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fence_create_data, num_fences)];
const _: [(); 4] = [(); core::mem::offset_of!(fence_create_data, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(fence_create_data, out_bind_fd)];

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
    _pad_0: [u8; 72],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_1: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 528],
    pub i_cdev: *mut cdev, // offset=528
    _pad_1: [u8; 24],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 528] = [(); core::mem::offset_of!(inode, i_cdev)];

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

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sync_device {
    pub dev_class: *mut class, // offset=0
    pub dev_num: u32, // offset=8
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=16
    pub cdev: *mut cdev, // offset=24
    pub lock: mutex, // offset=32
    pub dummy_fence: *mut dummy_spec_fence, // offset=56
    pub device_available: atomic_t, // offset=64
    pub name: [u8; 32], // offset=68
    pub version: u32, // offset=100
    pub l_lock: mutex, // offset=104
    pub fence_array_list: list_head, // offset=128
    pub wait_queue: wait_queue_head, // offset=144
}
unsafe impl Sync for sync_device {}
const _: [(); 168] = [(); core::mem::size_of::<sync_device>()];
const _: [(); 8] = [(); core::mem::align_of::<sync_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(sync_device, dev_class)];
const _: [(); 8] = [(); core::mem::offset_of!(sync_device, dev_num)];
const _: [(); 16] = [(); core::mem::offset_of!(sync_device, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(sync_device, cdev)];
const _: [(); 32] = [(); core::mem::offset_of!(sync_device, lock)];
const _: [(); 56] = [(); core::mem::offset_of!(sync_device, dummy_fence)];
const _: [(); 64] = [(); core::mem::offset_of!(sync_device, device_available)];
const _: [(); 68] = [(); core::mem::offset_of!(sync_device, name)];
const _: [(); 100] = [(); core::mem::offset_of!(sync_device, version)];
const _: [(); 104] = [(); core::mem::offset_of!(sync_device, l_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(sync_device, fence_array_list)];
const _: [(); 144] = [(); core::mem::offset_of!(sync_device, wait_queue)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sync_file {
    pub file: *mut file, // offset=0
    _pad_0: [u8; 112],
}
unsafe impl Sync for sync_file {}
const _: [(); 120] = [(); core::mem::size_of::<sync_file>()];
const _: [(); 8] = [(); core::mem::align_of::<sync_file>()];
const _: [(); 0] = [(); core::mem::offset_of!(sync_file, file)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1816],
    pub comm: [u8; 16], // offset=1816
    _pad_1: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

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

