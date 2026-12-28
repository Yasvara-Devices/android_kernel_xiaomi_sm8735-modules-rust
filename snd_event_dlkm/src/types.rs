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

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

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
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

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

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_client {
    pub node: list_head, // offset=0
    pub dev: *mut device, // offset=16
    pub ops: *const snd_event_ops, // offset=24
    pub data: *mut core::ffi::c_void, // offset=32
    pub attached: bool, // offset=40
    pub state: bool, // offset=41
    _pad_0: [u8; 6],
}
unsafe impl Sync for snd_event_client {}
const _: [(); 48] = [(); core::mem::size_of::<snd_event_client>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_client, node)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_event_client, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_event_client, ops)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_event_client, data)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_event_client, attached)];
const _: [(); 41] = [(); core::mem::offset_of!(snd_event_client, state)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_client_array {
    pub dev: *mut device, // offset=0
    pub clnt: *mut snd_event_client, // offset=8
    pub data: *mut core::ffi::c_void, // offset=16
    pub compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, // offset=24
}
unsafe impl Sync for snd_event_client_array {}
const _: [(); 32] = [(); core::mem::size_of::<snd_event_client_array>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_client_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_client_array, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_client_array, clnt)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_event_client_array, data)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_event_client_array, compare)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_clients {
    pub num_clients: u64, // offset=0
    pub cl_arr: *mut snd_event_client_array, // offset=8
}
unsafe impl Sync for snd_event_clients {}
const _: [(); 16] = [(); core::mem::size_of::<snd_event_clients>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_clients>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_clients, num_clients)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_clients, cl_arr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_ops {
    pub enable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub disable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for snd_event_ops {}
const _: [(); 16] = [(); core::mem::size_of::<snd_event_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_ops, enable)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_ops, disable)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_master {
    pub dev: *mut device, // offset=0
    pub ops: *const snd_event_ops, // offset=8
    pub data: *mut core::ffi::c_void, // offset=16
    pub state: bool, // offset=24
    pub fwk_state: bool, // offset=25
    pub clients_found: bool, // offset=26
    _pad_0: [u8; 5],
    pub clients: *mut snd_event_clients, // offset=32
}
unsafe impl Sync for snd_master {}
const _: [(); 40] = [(); core::mem::size_of::<snd_master>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_master>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_master, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_master, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_master, data)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_master, state)];
const _: [(); 25] = [(); core::mem::offset_of!(snd_master, fwk_state)];
const _: [(); 26] = [(); core::mem::offset_of!(snd_master, clients_found)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_master, clients)];

