// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_mem_rmnet_mem_nl_c_12_1_
pub const RMNET_MEM_CMD_UNSPEC: u32 = 0 as u32;
pub const RMNET_MEM_CMD_UPDATE_MODE: u32 = 1 as u32;
pub const RMNET_MEM_CMD_UPDATE_POOL_SIZE: u32 = 2 as u32;
pub const RMNET_MEM_CMD_UPDATE_PEAK_POOL_SIZE: u32 = 3 as u32;
pub const RMNET_MEM_CMD_SET_LOWMEM_MODE: u32 = 4 as u32;
pub const __RMNET_MEM_GENL_CMD_MAX: u32 = 5 as u32;

// enum hrtimer_mode
pub const HRTIMER_MODE_ABS: u32 = 0 as u32;
pub const HRTIMER_MODE_REL: u32 = 1 as u32;
pub const HRTIMER_MODE_PINNED: u32 = 2 as u32;
pub const HRTIMER_MODE_SOFT: u32 = 4 as u32;
pub const HRTIMER_MODE_HARD: u32 = 8 as u32;
pub const HRTIMER_MODE_LAZY_REARM: u32 = 16 as u32;
pub const HRTIMER_MODE_ABS_PINNED: u32 = 2 as u32;
pub const HRTIMER_MODE_REL_PINNED: u32 = 3 as u32;
pub const HRTIMER_MODE_ABS_SOFT: u32 = 4 as u32;
pub const HRTIMER_MODE_REL_SOFT: u32 = 5 as u32;
pub const HRTIMER_MODE_ABS_PINNED_SOFT: u32 = 6 as u32;
pub const HRTIMER_MODE_REL_PINNED_SOFT: u32 = 7 as u32;
pub const HRTIMER_MODE_ABS_HARD: u32 = 8 as u32;
pub const HRTIMER_MODE_REL_HARD: u32 = 9 as u32;
pub const HRTIMER_MODE_ABS_PINNED_HARD: u32 = 10 as u32;
pub const HRTIMER_MODE_REL_PINNED_HARD: u32 = 11 as u32;

// enum hrtimer_restart
pub const HRTIMER_NORESTART: u32 = 0 as u32;
pub const HRTIMER_RESTART: u32 = 1 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub arr: *const kparam_array,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d1d513650c0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d1d513650c0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d1d513650c0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d1d513650c0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d1d51428e1c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d1d51428e1c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d1d51428e1c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d1d51428e1c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d1d514ecb78 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d1d514ecb78 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d1d514ecb78>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d1d514ecb78>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_271d34daf962 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_271d34daf962 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_271d34daf962>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_271d34daf962>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_271d34f3741a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_271d34f3741a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_271d34f3741a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_271d34f3741a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_271d34ffb176 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_271d34ffb176 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_271d34ffb176>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_271d34ffb176>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_520d7c2dc892 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_520d7c2dc892 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_520d7c2dc892>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_520d7c2dc892>()];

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
pub struct __anon_rec_a21d42ebbeab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a21d42ebbeab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a21d42ebbeab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a21d42ebbeab>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a21d42f7fc07 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a21d42f7fc07 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a21d42f7fc07>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a21d42f7fc07>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb1d4829e532 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cb1d4829e532 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cb1d4829e532>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cb1d4829e532>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb1d4836228e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cb1d4836228e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cb1d4836228e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cb1d4836228e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb1d484e9d46 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cb1d484e9d46 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cb1d484e9d46>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cb1d484e9d46>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f41d4d744915 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f41d4d744915 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f41d4d744915>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f41d4d744915>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f41d4d808671 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f41d4d808671 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f41d4d808671>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f41d4d808671>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f60d8fae2ca9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f60d8fae2ca9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f60d8fae2ca9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f60d8fae2ca9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f60d8fbed5b3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f60d8fbed5b3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f60d8fbed5b3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f60d8fbed5b3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f60d8fc2be8a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f60d8fc2be8a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f60d8fc2be8a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f60d8fc2be8a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fe1d2fb54d93 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fe1d2fb54d93 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fe1d2fb54d93>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fe1d2fb54d93>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fe1d2fc18aef {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fe1d2fc18aef {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fe1d2fc18aef>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fe1d2fc18aef>()];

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

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_family {
    pub hdrsize: u32, // offset=0
    pub name: [u8; 16], // offset=4
    pub version: u32, // offset=20
    pub maxattr: u32, // offset=24
    _pad_0: [u8; 1],
    pub n_ops: u8, // offset=29
    _pad_1: [u8; 10],
    pub policy: *const nla_policy, // offset=40
    _pad_2: [u8; 32],
    pub ops: *const genl_ops, // offset=80
    _pad_3: [u8; 72],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 24] = [(); core::mem::offset_of!(genl_family, maxattr)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_family, policy)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_info {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut nlattr, // offset=32
    _pad_1: [u8; 64],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_ops {
    pub doit: Option<unsafe extern "C" fn(*mut sk_buff, *mut genl_info) -> i32>, // offset=0
    _pad_0: [u8; 36],
    pub cmd: u8, // offset=44
    _pad_1: [u8; 3],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hrtimer {
    _pad_0: [u8; 80],
}
unsafe impl Sync for hrtimer {}
const _: [(); 80] = [(); core::mem::size_of::<hrtimer>()];
const _: [(); 8] = [(); core::mem::align_of::<hrtimer>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param {
    pub name: *const u8, // offset=0
    pub r#mod: *mut module, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub perm: u16, // offset=24
    pub level: i8, // offset=26
    pub flags: u8, // offset=27
    _pad_0: [u8; 4],
    pub arg: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for kernel_param {}
impl kernel_param {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_arr(this: *mut Self) -> *mut *const kparam_array {
        (this as *mut u8).add(32) as *mut *const kparam_array
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_arr(this: *const Self) -> *const kparam_array {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const *const kparam_array)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_arr(this: *mut Self, __val: *const kparam_array) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut *const kparam_array, __val);
    }
}
const _: [(); 40] = [(); core::mem::size_of::<kernel_param>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_param, name)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param, r#mod)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kernel_param, perm)];
const _: [(); 26] = [(); core::mem::offset_of!(kernel_param, level)];
const _: [(); 27] = [(); core::mem::offset_of!(kernel_param, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arg)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];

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
pub struct kparam_array {
    pub max: u32, // offset=0
    pub elemsize: u32, // offset=4
    pub num: *mut u32, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub elem: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for kparam_array {}
const _: [(); 32] = [(); core::mem::size_of::<kparam_array>()];
const _: [(); 8] = [(); core::mem::align_of::<kparam_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(kparam_array, max)];
const _: [(); 4] = [(); core::mem::offset_of!(kparam_array, elemsize)];
const _: [(); 8] = [(); core::mem::offset_of!(kparam_array, num)];
const _: [(); 16] = [(); core::mem::offset_of!(kparam_array, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kparam_array, elem)];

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

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mem_info {
    pub addr: *mut page, // offset=0
    pub mem_head: list_head, // offset=8
    pub order: u8, // offset=24
    _pad_0: [u8; 7],
}
unsafe impl Sync for mem_info {}
const _: [(); 32] = [(); core::mem::size_of::<mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mem_info, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(mem_info, mem_head)];
const _: [(); 24] = [(); core::mem::offset_of!(mem_info, order)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    pub validation_type: u8, // offset=1
    _pad_0: [u8; 6],
    pub min: i16, // offset=8
    pub max: i16, // offset=10
    _pad_1: [u8; 4],
}
unsafe impl Sync for nla_policy {}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(nla_policy, validation_type)];
const _: [(); 8] = [(); core::mem::offset_of!(nla_policy, min)];
const _: [(); 10] = [(); core::mem::offset_of!(nla_policy, max)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct nlattr {
    _pad_0: [u8; 4],
}
unsafe impl Sync for nlattr {}
const _: [(); 4] = [(); core::mem::size_of::<nlattr>()];
const _: [(); 2] = [(); core::mem::align_of::<nlattr>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_notifier_head {
    pub head: *mut notifier_block, // offset=0
}
unsafe impl Sync for raw_notifier_head {}
const _: [(); 8] = [(); core::mem::size_of::<raw_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<raw_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_notifier_head, head)];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_mem_notif_s {
    pub chain: raw_notifier_head, // offset=0
    pub lock: spinlock, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for rmnet_mem_notif_s {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_mem_notif_s>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_mem_notif_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_mem_notif_s, chain)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_mem_notif_s, lock)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_memzone_req {
    pub zone: i32, // offset=0
    pub valid: i32, // offset=4
}
unsafe impl Sync for rmnet_memzone_req {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_memzone_req>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_memzone_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_memzone_req, zone)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_memzone_req, valid)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_pool_update_req {
    pub poolsize: [u32; 4], // offset=0
    pub valid_mask: u32, // offset=16
}
unsafe impl Sync for rmnet_pool_update_req {}
const _: [(); 20] = [(); core::mem::size_of::<rmnet_pool_update_req>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_pool_update_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_pool_update_req, poolsize)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_pool_update_req, valid_mask)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 232],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

