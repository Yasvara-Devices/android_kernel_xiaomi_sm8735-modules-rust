// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum pid_type
pub const PIDTYPE_PID: u32 = 0 as u32;
pub const PIDTYPE_TGID: u32 = 1 as u32;
pub const PIDTYPE_PGID: u32 = 2 as u32;
pub const PIDTYPE_SID: u32 = 3 as u32;
pub const PIDTYPE_MAX: u32 = 4 as u32;

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_4a72669e4020 {
    pub __val: *mut cam_sched_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_4a72669e4020 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_4a72669e4020>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_4a72669e4020>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct callback_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for callback_head {}
const _: [(); 16] = [(); core::mem::size_of::<callback_head>()];
const _: [(); 8] = [(); core::mem::align_of::<callback_head>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cam_sched_data {
    pub flag: [u8; 8], // offset=0
    pub offset: u8, // offset=8
    _pad_0: [u8; 3],
    pub pids: [i32; 5], // offset=12
    pub ctl_cpus: cpumask, // offset=32
    pub rcu: callback_head, // offset=40
}
unsafe impl Sync for cam_sched_data {}
const _: [(); 56] = [(); core::mem::size_of::<cam_sched_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cam_sched_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cam_sched_data, flag)];
const _: [(); 8] = [(); core::mem::offset_of!(cam_sched_data, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cam_sched_data, pids)];
const _: [(); 32] = [(); core::mem::offset_of!(cam_sched_data, ctl_cpus)];
const _: [(); 40] = [(); core::mem::offset_of!(cam_sched_data, rcu)];

// module-local | clang sizeof=246552 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cammsger_dev {
    pub name: [u8; 25], // offset=0
    pub version: [u8; 25], // offset=25
    _pad_0: [u8; 6],
    pub cammsger_class: *mut class, // offset=56
    pub cammsger_major: u32, // offset=64
    pub devt: u32, // offset=68
    pub device: *mut device, // offset=72
    pub dev_fops: file_operations, // offset=80
    pub g_lock: mutex, // offset=360
    pub r_entity_count: i32, // offset=384
    _pad_1: [u8; 4],
    pub readers: [r_entity; 7], // offset=392
    pub debug: i32, // offset=244496
    pub d_cache: [u8; 2048], // offset=244500
    _pad_2: [u8; 4],
}
unsafe impl Sync for cammsger_dev {}
const _: [(); 246552] = [(); core::mem::size_of::<cammsger_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<cammsger_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cammsger_dev, name)];
const _: [(); 25] = [(); core::mem::offset_of!(cammsger_dev, version)];
const _: [(); 56] = [(); core::mem::offset_of!(cammsger_dev, cammsger_class)];
const _: [(); 64] = [(); core::mem::offset_of!(cammsger_dev, cammsger_major)];
const _: [(); 68] = [(); core::mem::offset_of!(cammsger_dev, devt)];
const _: [(); 72] = [(); core::mem::offset_of!(cammsger_dev, device)];
const _: [(); 80] = [(); core::mem::offset_of!(cammsger_dev, dev_fops)];
const _: [(); 360] = [(); core::mem::offset_of!(cammsger_dev, g_lock)];
const _: [(); 384] = [(); core::mem::offset_of!(cammsger_dev, r_entity_count)];
const _: [(); 392] = [(); core::mem::offset_of!(cammsger_dev, readers)];
const _: [(); 244496] = [(); core::mem::offset_of!(cammsger_dev, debug)];
const _: [(); 244500] = [(); core::mem::offset_of!(cammsger_dev, d_cache)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct files_struct { _opaque: [u8; 0] }
unsafe impl Sync for files_struct {}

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
pub struct kuid_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kuid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kuid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kuid_t>()];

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

// module-local | clang sizeof=2172 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct m_item {
    pub used: i32, // offset=0
    pub from: [u8; 60], // offset=4
    pub to: [u8; 60], // offset=64
    pub data: [u8; 2048], // offset=124
}
unsafe impl Sync for m_item {}
const _: [(); 2172] = [(); core::mem::size_of::<m_item>()];
const _: [(); 4] = [(); core::mem::align_of::<m_item>()];
const _: [(); 0] = [(); core::mem::offset_of!(m_item, used)];
const _: [(); 4] = [(); core::mem::offset_of!(m_item, from)];
const _: [(); 64] = [(); core::mem::offset_of!(m_item, to)];
const _: [(); 124] = [(); core::mem::offset_of!(m_item, data)];

// kernel-abi | clang sizeof=1472 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct mm_struct {
    _pad_0: [u8; 1472],
}
unsafe impl Sync for mm_struct {}
const _: [(); 1472] = [(); core::mem::size_of::<mm_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<mm_struct>()];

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

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pid {
    _pad_0: [u8; 128],
}
unsafe impl Sync for pid {}
const _: [(); 128] = [(); core::mem::size_of::<pid>()];
const _: [(); 8] = [(); core::mem::align_of::<pid>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

// module-local | clang sizeof=34872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct r_entity {
    pub pid: i32, // offset=0
    pub tgid: i32, // offset=4
    pub used: i32, // offset=8
    pub rear: i32, // offset=12
    pub front: i32, // offset=16
    _pad_0: [u8; 4],
    pub fp: *mut file, // offset=24
    pub name: [u8; 60], // offset=32
    pub msgs: [m_item; 16], // offset=92
    _pad_1: [u8; 4],
    pub wait_queue: wait_queue_head, // offset=34848
}
unsafe impl Sync for r_entity {}
const _: [(); 34872] = [(); core::mem::size_of::<r_entity>()];
const _: [(); 8] = [(); core::mem::align_of::<r_entity>()];
const _: [(); 0] = [(); core::mem::offset_of!(r_entity, pid)];
const _: [(); 4] = [(); core::mem::offset_of!(r_entity, tgid)];
const _: [(); 8] = [(); core::mem::offset_of!(r_entity, used)];
const _: [(); 12] = [(); core::mem::offset_of!(r_entity, rear)];
const _: [(); 16] = [(); core::mem::offset_of!(r_entity, front)];
const _: [(); 24] = [(); core::mem::offset_of!(r_entity, fp)];
const _: [(); 32] = [(); core::mem::offset_of!(r_entity, name)];
const _: [(); 92] = [(); core::mem::offset_of!(r_entity, msgs)];
const _: [(); 34848] = [(); core::mem::offset_of!(r_entity, wait_queue)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rq { _opaque: [u8; 0] }
unsafe impl Sync for rq {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rq_flags { _opaque: [u8; 0] }
unsafe impl Sync for rq_flags {}

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct submodule {
    pub init: Option<unsafe extern "C" fn()>, // offset=0
    pub write: Option<unsafe extern "C" fn(*mut file, *mut u8, i32, *mut u8) -> i32>, // offset=8
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, i32, *mut u8) -> i32>, // offset=16
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct, *mut u8) -> u32>, // offset=24
    pub ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64, *mut u8)>, // offset=32
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file)>, // offset=40
}
unsafe impl Sync for submodule {}
const _: [(); 48] = [(); core::mem::size_of::<submodule>()];
const _: [(); 8] = [(); core::mem::align_of::<submodule>()];
const _: [(); 0] = [(); core::mem::offset_of!(submodule, init)];
const _: [(); 8] = [(); core::mem::offset_of!(submodule, write)];
const _: [(); 16] = [(); core::mem::offset_of!(submodule, read)];
const _: [(); 24] = [(); core::mem::offset_of!(submodule, poll)];
const _: [(); 32] = [(); core::mem::offset_of!(submodule, ioctl)];
const _: [(); 40] = [(); core::mem::offset_of!(submodule, release)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 24],
    pub __state: u32, // offset=24
    _pad_1: [u8; 892],
    pub nr_cpus_allowed: i32, // offset=920
    _pad_2: [u8; 4],
    pub cpus_ptr: *const cpumask, // offset=928
    _pad_3: [u8; 200],
    pub tasks: list_head, // offset=1136
    _pad_4: [u8; 64],
    pub mm: *mut mm_struct, // offset=1216
    _pad_5: [u8; 16],
    pub exit_state: i32, // offset=1240
    _pad_6: [u8; 100],
    pub pid: i32, // offset=1344
    pub tgid: i32, // offset=1348
    _pad_7: [u8; 448],
    pub cred: *const cred, // offset=1800
    _pad_8: [u8; 8],
    pub comm: [u8; 16], // offset=1816
    _pad_9: [u8; 24],
    pub files: *mut files_struct, // offset=1856
    _pad_10: [u8; 2104],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 24] = [(); core::mem::offset_of!(task_struct, __state)];
const _: [(); 920] = [(); core::mem::offset_of!(task_struct, nr_cpus_allowed)];
const _: [(); 928] = [(); core::mem::offset_of!(task_struct, cpus_ptr)];
const _: [(); 1136] = [(); core::mem::offset_of!(task_struct, tasks)];
const _: [(); 1216] = [(); core::mem::offset_of!(task_struct, mm)];
const _: [(); 1240] = [(); core::mem::offset_of!(task_struct, exit_state)];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];
const _: [(); 1800] = [(); core::mem::offset_of!(task_struct, cred)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];
const _: [(); 1856] = [(); core::mem::offset_of!(task_struct, files)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct thread_info {
    _pad_0: [u8; 16],
    pub cpu: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for thread_info {}
const _: [(); 24] = [(); core::mem::size_of::<thread_info>()];
const _: [(); 8] = [(); core::mem::align_of::<thread_info>()];
const _: [(); 16] = [(); core::mem::offset_of!(thread_info, cpu)];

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

