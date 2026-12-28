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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b679b2d542f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b679b2d542f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b679b2d542f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b679b2d542f7>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct completion {
    pub done: u32, // offset=0
    _pad_0: [u8; 4],
    pub wait: swait_queue_head, // offset=8
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];
const _: [(); 0] = [(); core::mem::offset_of!(completion, done)];
const _: [(); 8] = [(); core::mem::offset_of!(completion, wait)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_partition_header {
    pub partition_type: u32, // offset=0
    pub region_offset: u32, // offset=4
    pub region_size: u32, // offset=8
}
unsafe impl Sync for global_partition_header {}
const _: [(); 12] = [(); core::mem::size_of::<global_partition_header>()];
const _: [(); 4] = [(); core::mem::align_of::<global_partition_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_partition_header, partition_type)];
const _: [(); 4] = [(); core::mem::offset_of!(global_partition_header, region_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(global_partition_header, region_size)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct global_region_info {
    pub virt_base: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for global_region_info {}
const _: [(); 16] = [(); core::mem::size_of::<global_region_info>()];
const _: [(); 8] = [(); core::mem::align_of::<global_region_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(global_region_info, virt_base)];

// module-local | clang sizeof=16896 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct handle_t {
    pub handle_bitmap: [i32; 128], // offset=0
    pub handle_data: [i32; 4096], // offset=512
}
unsafe impl Sync for handle_t {}
const _: [(); 16896] = [(); core::mem::size_of::<handle_t>()];
const _: [(); 4] = [(); core::mem::align_of::<handle_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(handle_t, handle_bitmap)];
const _: [(); 512] = [(); core::mem::offset_of!(handle_t, handle_data)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipclite_api_list {
    _pad_0: [u8; 56],
}
unsafe impl Sync for ipclite_api_list {}
const _: [(); 56] = [(); core::mem::size_of::<ipclite_api_list>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_api_list>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_test_params {
    pub wait: u32, // offset=0
    pub num_pings: u32, // offset=4
    pub num_itr: u32, // offset=8
    pub selected_senders: u32, // offset=12
    pub selected_receivers: u32, // offset=16
    pub selected_test_case: u32, // offset=20
    pub enabled_cores: u32, // offset=24
    pub num_thread: u32, // offset=28
    pub num_senders: u32, // offset=32
    pub num_receivers: u32, // offset=36
}
unsafe impl Sync for ipclite_test_params {}
const _: [(); 40] = [(); core::mem::size_of::<ipclite_test_params>()];
const _: [(); 4] = [(); core::mem::align_of::<ipclite_test_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_test_params, wait)];
const _: [(); 4] = [(); core::mem::offset_of!(ipclite_test_params, num_pings)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_test_params, num_itr)];
const _: [(); 12] = [(); core::mem::offset_of!(ipclite_test_params, selected_senders)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_test_params, selected_receivers)];
const _: [(); 20] = [(); core::mem::offset_of!(ipclite_test_params, selected_test_case)];
const _: [(); 24] = [(); core::mem::offset_of!(ipclite_test_params, enabled_cores)];
const _: [(); 28] = [(); core::mem::offset_of!(ipclite_test_params, num_thread)];
const _: [(); 32] = [(); core::mem::offset_of!(ipclite_test_params, num_senders)];
const _: [(); 36] = [(); core::mem::offset_of!(ipclite_test_params, num_receivers)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipclite_thread_data {
    pub thread: *mut task_struct, // offset=0
    pub t_id: i32, // offset=8
    pub num_pings: i32, // offset=12
    pub pings_sent: [i32; 9], // offset=16
    pub pings_received: [i32; 9], // offset=52
    pub wq: wait_queue_head, // offset=88
    pub run: bool, // offset=112
    _pad_0: [u8; 7],
}
unsafe impl Sync for ipclite_thread_data {}
const _: [(); 120] = [(); core::mem::size_of::<ipclite_thread_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ipclite_thread_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipclite_thread_data, thread)];
const _: [(); 8] = [(); core::mem::offset_of!(ipclite_thread_data, t_id)];
const _: [(); 12] = [(); core::mem::offset_of!(ipclite_thread_data, num_pings)];
const _: [(); 16] = [(); core::mem::offset_of!(ipclite_thread_data, pings_sent)];
const _: [(); 52] = [(); core::mem::offset_of!(ipclite_thread_data, pings_received)];
const _: [(); 88] = [(); core::mem::offset_of!(ipclite_thread_data, wq)];
const _: [(); 112] = [(); core::mem::offset_of!(ipclite_thread_data, run)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipcmem_partition_header {
    pub r#type: u32, // offset=0
    pub desc_offset: u32, // offset=4
    pub desc_size: u32, // offset=8
    pub fifo0_offset: u32, // offset=12
    pub fifo0_size: u32, // offset=16
    pub fifo1_offset: u32, // offset=20
    pub fifo1_size: u32, // offset=24
    pub status: u32, // offset=28
}
unsafe impl Sync for ipcmem_partition_header {}
const _: [(); 32] = [(); core::mem::size_of::<ipcmem_partition_header>()];
const _: [(); 4] = [(); core::mem::align_of::<ipcmem_partition_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipcmem_partition_header, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(ipcmem_partition_header, desc_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(ipcmem_partition_header, desc_size)];
const _: [(); 12] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo0_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo0_size)];
const _: [(); 20] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo1_offset)];
const _: [(); 24] = [(); core::mem::offset_of!(ipcmem_partition_header, fifo1_size)];
const _: [(); 28] = [(); core::mem::offset_of!(ipcmem_partition_header, status)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swait_queue_head {
    pub lock: raw_spinlock, // offset=0
    _pad_0: [u8; 4],
    pub task_list: list_head, // offset=8
}
unsafe impl Sync for swait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<swait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<swait_queue_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(swait_queue_head, lock)];
const _: [(); 8] = [(); core::mem::offset_of!(swait_queue_head, task_list)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    pub lock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub head: list_head, // offset=8
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(wait_queue_head, lock)];
const _: [(); 8] = [(); core::mem::offset_of!(wait_queue_head, head)];

