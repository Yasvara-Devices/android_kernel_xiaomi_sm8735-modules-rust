// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum arg_type
pub const SI_AT_END: u32 = 0 as u32;
pub const SI_AT_IB: u32 = 1 as u32;
pub const SI_AT_OB: u32 = 2 as u32;
pub const SI_AT_IO: u32 = 3 as u32;
pub const SI_AT_OO: u32 = 4 as u32;

// enum si_object_type
pub const SI_OT_USER: u32 = 1 as u32;
pub const SI_OT_CB_OBJECT: u32 = 2 as u32;
pub const SI_OT_ROOT: u32 = 8 as u32;
pub const SI_OT_NULL: u32 = 16 as u32;

// enum state
pub const XST_NEW: u32 = 0 as u32;
pub const XST_PENDING: u32 = 1 as u32;
pub const XST_PROCESSING: u32 = 2 as u32;
pub const XST_PROCESSED: u32 = 3 as u32;
pub const XST_TIMEDOUT: u32 = 4 as u32;

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Object {
    pub invoke: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>, // offset=0
    pub context: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for Object {}
const _: [(); 16] = [(); core::mem::size_of::<Object>()];
const _: [(); 8] = [(); core::mem::align_of::<Object>()];
const _: [(); 0] = [(); core::mem::offset_of!(Object, invoke)];
const _: [(); 8] = [(); core::mem::offset_of!(Object, context)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union ObjectArg {
    pub b: ObjectBuf,
    pub o: Object,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for ObjectArg {}
const _: [(); 16] = [(); core::mem::size_of::<ObjectArg>()];
const _: [(); 8] = [(); core::mem::align_of::<ObjectArg>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectBuf {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for ObjectBuf {}
const _: [(); 16] = [(); core::mem::size_of::<ObjectBuf>()];
const _: [(); 8] = [(); core::mem::align_of::<ObjectBuf>()];
const _: [(); 0] = [(); core::mem::offset_of!(ObjectBuf, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(ObjectBuf, size)];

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

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cb_object {
    pub object: si_object, // offset=0
    pub notify_on_release: i32, // offset=104
    _pad_0: [u8; 4],
    pub u_handle: i64, // offset=112
    pub si: *mut server_info, // offset=120
}
unsafe impl Sync for cb_object {}
const _: [(); 128] = [(); core::mem::size_of::<cb_object>()];
const _: [(); 8] = [(); core::mem::align_of::<cb_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(cb_object, object)];
const _: [(); 104] = [(); core::mem::offset_of!(cb_object, notify_on_release)];
const _: [(); 112] = [(); core::mem::offset_of!(cb_object, u_handle)];
const _: [(); 120] = [(); core::mem::offset_of!(cb_object, si)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cb_txn {
    pub refcount: kref, // offset=0
    pub context_id: u32, // offset=4
    pub u_handle: i64, // offset=8
    pub op: u64, // offset=16
    pub args: *mut si_arg, // offset=24
    pub errno: i32, // offset=32
    pub processing: u32, // offset=36
    pub u_args_sz: u64, // offset=40
    pub u_args: *mut smcinvoke_arg, // offset=48
    pub node: list_head, // offset=56
    pub completion: completion, // offset=72
}
unsafe impl Sync for cb_txn {}
const _: [(); 104] = [(); core::mem::size_of::<cb_txn>()];
const _: [(); 8] = [(); core::mem::align_of::<cb_txn>()];
const _: [(); 0] = [(); core::mem::offset_of!(cb_txn, refcount)];
const _: [(); 4] = [(); core::mem::offset_of!(cb_txn, context_id)];
const _: [(); 8] = [(); core::mem::offset_of!(cb_txn, u_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(cb_txn, op)];
const _: [(); 24] = [(); core::mem::offset_of!(cb_txn, args)];
const _: [(); 32] = [(); core::mem::offset_of!(cb_txn, errno)];
const _: [(); 36] = [(); core::mem::offset_of!(cb_txn, processing)];
const _: [(); 40] = [(); core::mem::offset_of!(cb_txn, u_args_sz)];
const _: [(); 48] = [(); core::mem::offset_of!(cb_txn, u_args)];
const _: [(); 56] = [(); core::mem::offset_of!(cb_txn, node)];
const _: [(); 72] = [(); core::mem::offset_of!(cb_txn, completion)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 232],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct elf32_hdr {
    _pad_0: [u8; 28],
    pub e_phoff: u32, // offset=28
    _pad_1: [u8; 12],
    pub e_phnum: u16, // offset=44
    _pad_2: [u8; 6],
}
unsafe impl Sync for elf32_hdr {}
const _: [(); 52] = [(); core::mem::size_of::<elf32_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<elf32_hdr>()];
const _: [(); 28] = [(); core::mem::offset_of!(elf32_hdr, e_phoff)];
const _: [(); 44] = [(); core::mem::offset_of!(elf32_hdr, e_phnum)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct elf32_phdr {
    _pad_0: [u8; 4],
    pub p_offset: u32, // offset=4
    _pad_1: [u8; 24],
}
unsafe impl Sync for elf32_phdr {}
const _: [(); 32] = [(); core::mem::size_of::<elf32_phdr>()];
const _: [(); 4] = [(); core::mem::align_of::<elf32_phdr>()];
const _: [(); 4] = [(); core::mem::offset_of!(elf32_phdr, p_offset)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct elf64_hdr {
    _pad_0: [u8; 32],
    pub e_phoff: u64, // offset=32
    _pad_1: [u8; 16],
    pub e_phnum: u16, // offset=56
    _pad_2: [u8; 6],
}
unsafe impl Sync for elf64_hdr {}
const _: [(); 64] = [(); core::mem::size_of::<elf64_hdr>()];
const _: [(); 8] = [(); core::mem::align_of::<elf64_hdr>()];
const _: [(); 32] = [(); core::mem::offset_of!(elf64_hdr, e_phoff)];
const _: [(); 56] = [(); core::mem::offset_of!(elf64_hdr, e_phnum)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct elf64_phdr {
    _pad_0: [u8; 8],
    pub p_offset: u64, // offset=8
    _pad_1: [u8; 40],
}
unsafe impl Sync for elf64_phdr {}
const _: [(); 56] = [(); core::mem::size_of::<elf64_phdr>()];
const _: [(); 8] = [(); core::mem::align_of::<elf64_phdr>()];
const _: [(); 8] = [(); core::mem::offset_of!(elf64_phdr, p_offset)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 8],
    pub f_op: *const file_operations, // offset=8
    _pad_1: [u8; 8],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_2: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 8] = [(); core::mem::offset_of!(file, f_op)];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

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
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware {
    pub size: u64, // offset=0
    pub data: *const u8, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware, size)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware, data)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 896],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    _pad_0: [u8; 32],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_compat_context {
    pub dev: *mut core::ffi::c_void, // offset=0
    pub sbuf: *mut u8, // offset=8
    pub sbuf_len: u32, // offset=16
    _pad_0: [u8; 4],
    pub shm: qtee_shm, // offset=24
    pub app_arch: u8, // offset=48
    _pad_1: [u8; 7],
    pub client_env: Object, // offset=56
    pub app_loader: Object, // offset=72
    pub app_controller: Object, // offset=88
}
unsafe impl Sync for qseecom_compat_context {}
const _: [(); 104] = [(); core::mem::size_of::<qseecom_compat_context>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_compat_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_compat_context, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_compat_context, sbuf)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_compat_context, sbuf_len)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_compat_context, shm)];
const _: [(); 48] = [(); core::mem::offset_of!(qseecom_compat_context, app_arch)];
const _: [(); 56] = [(); core::mem::offset_of!(qseecom_compat_context, client_env)];
const _: [(); 72] = [(); core::mem::offset_of!(qseecom_compat_context, app_loader)];
const _: [(); 88] = [(); core::mem::offset_of!(qseecom_compat_context, app_controller)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_drv_ops {
    pub qseecom_send_command: Option<unsafe extern "C" fn(*mut qseecom_handle, *mut core::ffi::c_void, u32, *mut core::ffi::c_void, u32) -> i32>, // offset=0
    pub qseecom_start_app: Option<unsafe extern "C" fn(*mut *mut qseecom_handle, *mut u8, u32) -> i32>, // offset=8
    pub qseecom_shutdown_app: Option<unsafe extern "C" fn(*mut *mut qseecom_handle) -> i32>, // offset=16
    pub qseecom_process_listener_from_smcinvoke: Option<unsafe extern "C" fn(*mut u32, *mut u64, *mut u32) -> i32>, // offset=24
}
unsafe impl Sync for qseecom_drv_ops {}
const _: [(); 32] = [(); core::mem::size_of::<qseecom_drv_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_drv_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qseecom_drv_ops, qseecom_send_command)];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_drv_ops, qseecom_start_app)];
const _: [(); 16] = [(); core::mem::offset_of!(qseecom_drv_ops, qseecom_shutdown_app)];
const _: [(); 24] = [(); core::mem::offset_of!(qseecom_drv_ops, qseecom_process_listener_from_smcinvoke)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qseecom_handle {
    _pad_0: [u8; 24],
}
unsafe impl Sync for qseecom_handle {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_handle>()];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qtee_shm {
    pub paddr: u64, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for qtee_shm {}
const _: [(); 24] = [(); core::mem::size_of::<qtee_shm>()];
const _: [(); 8] = [(); core::mem::align_of::<qtee_shm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qtee_shm, paddr)];
const _: [(); 8] = [(); core::mem::offset_of!(qtee_shm, vaddr)];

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

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct server_info {
    pub comm: [u8; 16], // offset=0
    pub refcount: kref, // offset=16
    pub dead: i32, // offset=20
    pub cb_tx_list: list_head, // offset=24
    pub Q: wait_queue_head, // offset=40
}
unsafe impl Sync for server_info {}
const _: [(); 64] = [(); core::mem::size_of::<server_info>()];
const _: [(); 8] = [(); core::mem::align_of::<server_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(server_info, comm)];
const _: [(); 16] = [(); core::mem::offset_of!(server_info, refcount)];
const _: [(); 20] = [(); core::mem::offset_of!(server_info, dead)];
const _: [(); 24] = [(); core::mem::offset_of!(server_info, cb_tx_list)];
const _: [(); 40] = [(); core::mem::offset_of!(server_info, Q)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct si_arg {
    pub r#type: u32, // offset=0
    pub flags: u8, // offset=4
    _pad_0: [u8; 3],
    pub o: *mut si_object, // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for si_arg {}
impl si_arg {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_b(this: *mut Self) -> *mut si_buffer {
        (this as *mut u8).add(8) as *mut si_buffer
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_b(this: *const Self) -> si_buffer {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const si_buffer)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_b(this: *mut Self, __val: si_buffer) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut si_buffer, __val);
    }
}
const _: [(); 24] = [(); core::mem::size_of::<si_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<si_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(si_arg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(si_arg, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(si_arg, o)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct si_buffer {
    pub addr: *mut core::ffi::c_void, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for si_buffer {}
impl si_buffer {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_uaddr(this: *mut Self) -> *mut *mut core::ffi::c_void {
        (this as *mut u8).add(0) as *mut *mut core::ffi::c_void
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_uaddr(this: *const Self) -> *mut core::ffi::c_void {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const *mut core::ffi::c_void)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_uaddr(this: *mut Self, __val: *mut core::ffi::c_void) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut *mut core::ffi::c_void, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<si_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<si_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(si_buffer, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(si_buffer, size)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct si_object {
    _pad_0: [u8; 40],
    pub ops: *mut si_object_operations, // offset=40
    _pad_1: [u8; 56],
}
unsafe impl Sync for si_object {}
const _: [(); 104] = [(); core::mem::size_of::<si_object>()];
const _: [(); 8] = [(); core::mem::align_of::<si_object>()];
const _: [(); 40] = [(); core::mem::offset_of!(si_object, ops)];

// kernel-abi | clang sizeof=1704 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct si_object_invoke_ctx {
    _pad_0: [u8; 4],
    pub flags: u32, // offset=4
    _pad_1: [u8; 1696],
}
unsafe impl Sync for si_object_invoke_ctx {}
const _: [(); 1704] = [(); core::mem::size_of::<si_object_invoke_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<si_object_invoke_ctx>()];
const _: [(); 4] = [(); core::mem::offset_of!(si_object_invoke_ctx, flags)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct si_object_operations {
    pub release: Option<unsafe extern "C" fn(*mut si_object)>, // offset=0
    _pad_0: [u8; 8],
    pub dispatch: Option<unsafe extern "C" fn(u32, *mut si_object, u64, *mut si_arg) -> i32>, // offset=16
    pub notify: Option<unsafe extern "C" fn(u32, *mut si_object, i32)>, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for si_object_operations {}
const _: [(); 40] = [(); core::mem::size_of::<si_object_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<si_object_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(si_object_operations, release)];
const _: [(); 16] = [(); core::mem::offset_of!(si_object_operations, dispatch)];
const _: [(); 24] = [(); core::mem::offset_of!(si_object_operations, notify)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smcinvoke_accept {
    pub has_resp: u32, // offset=0
    pub result: i32, // offset=4
    pub op: u32, // offset=8
    pub counts: u32, // offset=12
    _pad_0: [u8; 4],
    pub argsize: u32, // offset=20
    pub txn_id: u64, // offset=24
    pub cbobj_id: i64, // offset=32
    _pad_1: [u8; 8],
    pub buf_addr: u64, // offset=48
}
unsafe impl Sync for smcinvoke_accept {}
const _: [(); 56] = [(); core::mem::size_of::<smcinvoke_accept>()];
const _: [(); 8] = [(); core::mem::align_of::<smcinvoke_accept>()];
const _: [(); 0] = [(); core::mem::offset_of!(smcinvoke_accept, has_resp)];
const _: [(); 4] = [(); core::mem::offset_of!(smcinvoke_accept, result)];
const _: [(); 8] = [(); core::mem::offset_of!(smcinvoke_accept, op)];
const _: [(); 12] = [(); core::mem::offset_of!(smcinvoke_accept, counts)];
const _: [(); 20] = [(); core::mem::offset_of!(smcinvoke_accept, argsize)];
const _: [(); 24] = [(); core::mem::offset_of!(smcinvoke_accept, txn_id)];
const _: [(); 32] = [(); core::mem::offset_of!(smcinvoke_accept, cbobj_id)];
const _: [(); 48] = [(); core::mem::offset_of!(smcinvoke_accept, buf_addr)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union smcinvoke_arg {
    pub b: smcinvoke_buf,
    pub o: smcinvoke_obj,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for smcinvoke_arg {}
const _: [(); 24] = [(); core::mem::size_of::<smcinvoke_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<smcinvoke_arg>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smcinvoke_buf {
    pub addr: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for smcinvoke_buf {}
const _: [(); 16] = [(); core::mem::size_of::<smcinvoke_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<smcinvoke_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(smcinvoke_buf, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(smcinvoke_buf, size)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smcinvoke_cmd_req {
    pub op: u32, // offset=0
    pub counts: u32, // offset=4
    pub result: i32, // offset=8
    pub argsize: u32, // offset=12
    pub args: u64, // offset=16
    _pad_0: [u8; 8],
}
unsafe impl Sync for smcinvoke_cmd_req {}
const _: [(); 32] = [(); core::mem::size_of::<smcinvoke_cmd_req>()];
const _: [(); 8] = [(); core::mem::align_of::<smcinvoke_cmd_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(smcinvoke_cmd_req, op)];
const _: [(); 4] = [(); core::mem::offset_of!(smcinvoke_cmd_req, counts)];
const _: [(); 8] = [(); core::mem::offset_of!(smcinvoke_cmd_req, result)];
const _: [(); 12] = [(); core::mem::offset_of!(smcinvoke_cmd_req, argsize)];
const _: [(); 16] = [(); core::mem::offset_of!(smcinvoke_cmd_req, args)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smcinvoke_obj {
    pub fd: i64, // offset=0
    pub cb_server_fd: i64, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for smcinvoke_obj {}
const _: [(); 24] = [(); core::mem::size_of::<smcinvoke_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<smcinvoke_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(smcinvoke_obj, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(smcinvoke_obj, cb_server_fd)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 8],
    pub private: *mut core::ffi::c_void, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut wait_queue_entry, u32, i32, *mut core::ffi::c_void) -> i32>, // offset=16
    pub entry: list_head, // offset=24
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::offset_of!(wait_queue_entry, private)];
const _: [(); 16] = [(); core::mem::offset_of!(wait_queue_entry, func)];
const _: [(); 24] = [(); core::mem::offset_of!(wait_queue_entry, entry)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

