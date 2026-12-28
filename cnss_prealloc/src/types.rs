// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6627aa1d7b40 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6627aa1d7b40 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6627aa1d7b40>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6627aa1d7b40>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_805a69d3ce26 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_805a69d3ce26 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_805a69d3ce26>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_805a69d3ce26>()];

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
pub struct __anon_rec_a930b5d02a9c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a930b5d02a9c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a930b5d02a9c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a930b5d02a9c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8c4f820 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8c4f820 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8c4f820>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8c4f820>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8cd4ca5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8cd4ca5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8cd4ca5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8cd4ca5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8d1357c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8d1357c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8d1357c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8d1357c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8d51e53 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8d51e53 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8d51e53>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8d51e53>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8d5a12a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8d5a12a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8d5a12a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8d5a12a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c830d8ddf5af {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c830d8ddf5af {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c830d8ddf5af>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c830d8ddf5af>()];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut attribute, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];
const _: [(); 32] = [(); core::mem::offset_of!(attribute_group, attrs)];

// module-local | clang sizeof=11064 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_alloc_info {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub stack_entries: [cnss_stack_entry; 16], // offset=8
    pub nr_entries: u32, // offset=11016
    _pad_0: [u8; 4],
    pub timestamp: u64, // offset=11024
    pub pid: i32, // offset=11032
    pub comm: [u8; 16], // offset=11036
    _pad_1: [u8; 4],
    pub requested_size: u64, // offset=11056
}
unsafe impl Sync for cnss_alloc_info {}
const _: [(); 11064] = [(); core::mem::size_of::<cnss_alloc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_alloc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_alloc_info, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_alloc_info, stack_entries)];
const _: [(); 11016] = [(); core::mem::offset_of!(cnss_alloc_info, nr_entries)];
const _: [(); 11024] = [(); core::mem::offset_of!(cnss_alloc_info, timestamp)];
const _: [(); 11032] = [(); core::mem::offset_of!(cnss_alloc_info, pid)];
const _: [(); 11036] = [(); core::mem::offset_of!(cnss_alloc_info, comm)];
const _: [(); 11056] = [(); core::mem::offset_of!(cnss_alloc_info, requested_size)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pool {
    pub size: u64, // offset=0
    pub min: i32, // offset=8
    pub name: [u8; 50], // offset=12
    _pad_0: [u8; 2],
    pub mp: *mut mempool, // offset=64
    pub cache: *mut kmem_cache, // offset=72
    pub pool_ptrs: *mut *mut core::ffi::c_void, // offset=80
    pub alloc_info: *mut cnss_alloc_info, // offset=88
    pub table_capacity: i32, // offset=96
    _pad_1: [u8; 4],
    pub stats: cnss_pool_stats, // offset=104
    pub kobj: kobject, // offset=152
}
unsafe impl Sync for cnss_pool {}
const _: [(); 216] = [(); core::mem::size_of::<cnss_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pool>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pool, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pool, min)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_pool, name)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_pool, mp)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_pool, cache)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_pool, pool_ptrs)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_pool, alloc_info)];
const _: [(); 96] = [(); core::mem::offset_of!(cnss_pool, table_capacity)];
const _: [(); 104] = [(); core::mem::offset_of!(cnss_pool, stats)];
const _: [(); 152] = [(); core::mem::offset_of!(cnss_pool, kobj)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pool_stats {
    pub alloc_count: u64, // offset=0
    pub free_count: u64, // offset=8
    pub current_bytes_allocated: u64, // offset=16
    pub peak_bytes_allocated: u64, // offset=24
    pub larger_pool_alloc_count: u64, // offset=32
    pub wasted_bytes_larger_pool: u64, // offset=40
}
unsafe impl Sync for cnss_pool_stats {}
const _: [(); 48] = [(); core::mem::size_of::<cnss_pool_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pool_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pool_stats, alloc_count)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pool_stats, free_count)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_pool_stats, current_bytes_allocated)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_pool_stats, peak_bytes_allocated)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_pool_stats, larger_pool_alloc_count)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_pool_stats, wasted_bytes_larger_pool)];

// module-local | clang sizeof=688 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_stack_entry {
    pub symbol: [u8; 666], // offset=0
    _pad_0: [u8; 6],
    pub offset: u64, // offset=672
    pub size: u64, // offset=680
}
unsafe impl Sync for cnss_stack_entry {}
const _: [(); 688] = [(); core::mem::size_of::<cnss_stack_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_stack_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_stack_entry, symbol)];
const _: [(); 672] = [(); core::mem::offset_of!(cnss_stack_entry, offset)];
const _: [(); 680] = [(); core::mem::offset_of!(cnss_stack_entry, size)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmem_cache { _opaque: [u8; 0] }
unsafe impl Sync for kmem_cache {}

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_type {
    pub release: Option<unsafe extern "C" fn(*mut kobject)>, // offset=0
    pub sysfs_ops: *const sysfs_ops, // offset=8
    _pad_0: [u8; 32],
}
unsafe impl Sync for kobj_type {}
const _: [(); 48] = [(); core::mem::size_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_type, release)];
const _: [(); 8] = [(); core::mem::offset_of!(kobj_type, sysfs_ops)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mempool {
    _pad_0: [u8; 72],
}
unsafe impl Sync for mempool {}
const _: [(); 72] = [(); core::mem::size_of::<mempool>()];
const _: [(); 8] = [(); core::mem::align_of::<mempool>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sysfs_ops {
    _pad_0: [u8; 16],
}
unsafe impl Sync for sysfs_ops {}
const _: [(); 16] = [(); core::mem::size_of::<sysfs_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sysfs_ops>()];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 964],
    pub rcu_read_lock_nesting: i32, // offset=964
    _pad_1: [u8; 376],
    pub pid: i32, // offset=1344
    _pad_2: [u8; 468],
    pub comm: [u8; 16], // offset=1816
    _pad_3: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 964] = [(); core::mem::offset_of!(task_struct, rcu_read_lock_nesting)];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

