// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0a6b65d291f9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0a6b65d291f9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0a6b65d291f9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0a6b65d291f9>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arr: *const kparam_array,
    pub arg: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3e4d2a0f4d39 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3e4d2a0f4d39 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3e4d2a0f4d39>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3e4d2a0f4d39>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3e4d2a133610 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3e4d2a133610 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3e4d2a133610>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3e4d2a133610>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3e4d2a171ee7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3e4d2a171ee7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3e4d2a171ee7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3e4d2a171ee7>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7b295e004469 {
    pub seq: u32, // offset=0
    _pad_0: [u8; 4],
    pub pkts: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for __anon_rec_7b295e004469 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_7b295e004469>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_7b295e004469>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, seq)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_7b295e004469, pkts)];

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

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_9e7b88ea00ae {
    pub roh_flag_word: u32,
    pub roh_ip_ttl: u8,
    pub roh_ip_tos: u8,
    pub roh_ip_frag_off: u16,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_9e7b88ea00ae {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_9e7b88ea00ae>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_9e7b88ea00ae>()];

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
pub struct __anon_rec_f3b7aab065b8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3b7aab065b8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3b7aab065b8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3b7aab065b8>()];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __rmnet_offload_knob {
    pub knob_val: u64, // offset=0
    pub knob_min: u64, // offset=8
    pub knob_max: u64, // offset=16
    pub knob_cb: Option<unsafe extern "C" fn(u64, u64) -> i32>, // offset=24
    pub knob_ops: kernel_param_ops, // offset=32
}
unsafe impl Sync for __rmnet_offload_knob {}
const _: [(); 64] = [(); core::mem::size_of::<__rmnet_offload_knob>()];
const _: [(); 8] = [(); core::mem::align_of::<__rmnet_offload_knob>()];
const _: [(); 0] = [(); core::mem::offset_of!(__rmnet_offload_knob, knob_val)];
const _: [(); 8] = [(); core::mem::offset_of!(__rmnet_offload_knob, knob_min)];
const _: [(); 16] = [(); core::mem::offset_of!(__rmnet_offload_knob, knob_max)];
const _: [(); 24] = [(); core::mem::offset_of!(__rmnet_offload_knob, knob_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(__rmnet_offload_knob, knob_ops)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_head {
    pub first: *mut hlist_node, // offset=0
}
unsafe impl Sync for hlist_head {}
const _: [(); 8] = [(); core::mem::size_of::<hlist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_head, first)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_node {
    pub next: *mut hlist_node, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_node {}
const _: [(); 16] = [(); core::mem::size_of::<hlist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_node, next)];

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
    pub arr: *const kparam_array, // offset=32
}
unsafe impl Sync for kernel_param {}
impl kernel_param {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_arg(this: *mut Self) -> *mut *mut core::ffi::c_void {
        (this as *mut u8).add(32) as *mut *mut core::ffi::c_void
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_arg(this: *const Self) -> *mut core::ffi::c_void {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const *mut core::ffi::c_void)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_arg(this: *mut Self, __val: *mut core::ffi::c_void) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut *mut core::ffi::c_void, __val);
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
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arr)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 8],
    pub set: Option<unsafe extern "C" fn(*const u8, *const kernel_param) -> i32>, // offset=8
    pub get: Option<unsafe extern "C" fn(*mut u8, *const kernel_param) -> i32>, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param_ops, set)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param_ops, get)];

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
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 184],
    pub features: u64, // offset=184
    _pad_1: [u8; 88],
    pub name: [u8; 16], // offset=280
    _pad_2: [u8; 2520],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 184] = [(); core::mem::offset_of!(net_device, features)];
const _: [(); 280] = [(); core::mem::offset_of!(net_device, name)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netdev_notifier_info {
    _pad_0: [u8; 16],
}
unsafe impl Sync for netdev_notifier_info {}
const _: [(); 16] = [(); core::mem::size_of::<netdev_notifier_info>()];
const _: [(); 8] = [(); core::mem::align_of::<netdev_notifier_info>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_rmnet_ps_ind {
    pub ps_on_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=0
    pub ps_off_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=8
    _pad_0: [u8; 16],
}
unsafe impl Sync for qmi_rmnet_ps_ind {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_rmnet_ps_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_rmnet_ps_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_rmnet_ps_ind, ps_on_handler)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_rmnet_ps_ind, ps_off_handler)];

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

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_frag_descriptor {
    pub list: list_head, // offset=0
    _pad_0: [u8; 16],
    pub dev: *mut net_device, // offset=32
    pub coal_bufsize: u32, // offset=40
    pub coal_bytes: u32, // offset=44
    pub len: u32, // offset=48
    pub hash: u32, // offset=52
    _pad_1: [u8; 4],
    pub tcp_seq: u32, // offset=60
    _pad_2: [u8; 2],
    pub tcp_flags: u16, // offset=66
    _pad_3: [u8; 2],
    pub gso_size: u16, // offset=70
    pub gso_segs: u16, // offset=72
    pub ip_len: u16, // offset=74
    pub trans_len: u16, // offset=76
    pub ip_proto: u8, // offset=78
    pub trans_proto: u8, // offset=79
    _pad_4: [u8; 8],
}
unsafe impl Sync for rmnet_frag_descriptor {}
impl rmnet_frag_descriptor {
    #[inline(always)]
    pub const unsafe fn __bf_get_csum_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_csum_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hdrs_valid(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hdrs_valid(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_flags_set(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_flags_set(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_seq_set(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_seq_set(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(81);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 88] = [(); core::mem::size_of::<rmnet_frag_descriptor>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_frag_descriptor>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_frag_descriptor, list)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_frag_descriptor, dev)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_frag_descriptor, coal_bufsize)];
const _: [(); 44] = [(); core::mem::offset_of!(rmnet_frag_descriptor, coal_bytes)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_frag_descriptor, len)];
const _: [(); 52] = [(); core::mem::offset_of!(rmnet_frag_descriptor, hash)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_frag_descriptor, tcp_seq)];
const _: [(); 66] = [(); core::mem::offset_of!(rmnet_frag_descriptor, tcp_flags)];
const _: [(); 70] = [(); core::mem::offset_of!(rmnet_frag_descriptor, gso_size)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_frag_descriptor, gso_segs)];
const _: [(); 74] = [(); core::mem::offset_of!(rmnet_frag_descriptor, ip_len)];
const _: [(); 76] = [(); core::mem::offset_of!(rmnet_frag_descriptor, trans_len)];
const _: [(); 78] = [(); core::mem::offset_of!(rmnet_frag_descriptor, ip_proto)];
const _: [(); 79] = [(); core::mem::offset_of!(rmnet_frag_descriptor, trans_proto)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct rmnet_map_control_command_header {
    _pad_0: [u8; 8],
}
unsafe impl Sync for rmnet_map_control_command_header {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_map_control_command_header>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_control_command_header>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind {
    pub priority: u8, // offset=0
    _pad_0: [u8; 7],
    pub dl_hdr_handler_v2: Option<unsafe extern "C" fn(*mut rmnet_map_dl_ind_hdr, *mut rmnet_map_control_command_header)>, // offset=8
    pub dl_trl_handler_v2: Option<unsafe extern "C" fn(*mut rmnet_map_dl_ind_trl, *mut rmnet_map_control_command_header)>, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for rmnet_map_dl_ind {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_map_dl_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_map_dl_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind, priority)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_dl_ind, dl_hdr_handler_v2)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_map_dl_ind, dl_trl_handler_v2)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind_hdr {
    pub le: __anon_rec_7b295e004469, // offset=0
}
unsafe impl Sync for rmnet_map_dl_ind_hdr {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_dl_ind_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_dl_ind_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind_hdr, le)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_dl_ind_trl {
    pub seq_le: u32, // offset=0
}
unsafe impl Sync for rmnet_map_dl_ind_trl {}
const _: [(); 4] = [(); core::mem::size_of::<rmnet_map_dl_ind_trl>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_dl_ind_trl>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_dl_ind_trl, seq_le)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_module_hook_register_info {
    pub hooknum: i32, // offset=0
    _pad_0: [u8; 4],
    pub func: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for rmnet_module_hook_register_info {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_module_hook_register_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_module_hook_register_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_module_hook_register_info, hooknum)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_module_hook_register_info, func)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_dl_marker_state {
    pub dl_ind: rmnet_map_dl_ind, // offset=0
    pub dl_marker_seq: u32, // offset=40
    pub dl_marker_pkts: u32, // offset=44
    pub dl_marker_cb_registered: bool, // offset=48
    pub dl_marker_start: bool, // offset=49
    _pad_0: [u8; 6],
}
unsafe impl Sync for rmnet_offload_dl_marker_state {}
const _: [(); 56] = [(); core::mem::size_of::<rmnet_offload_dl_marker_state>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_offload_dl_marker_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_dl_marker_state, dl_ind)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_offload_dl_marker_state, dl_marker_seq)];
const _: [(); 44] = [(); core::mem::offset_of!(rmnet_offload_dl_marker_state, dl_marker_pkts)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_offload_dl_marker_state, dl_marker_cb_registered)];
const _: [(); 49] = [(); core::mem::offset_of!(rmnet_offload_dl_marker_state, dl_marker_start)];

// module-local | clang sizeof=5208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_engine_state {
    pub roe_flow_pool: [rmnet_offload_flow; 50], // offset=0
    pub roe_nodes_used: u8, // offset=5200
    pub roe_recycle_idx: u8, // offset=5201
    _pad_0: [u8; 6],
}
unsafe impl Sync for rmnet_offload_engine_state {}
const _: [(); 5208] = [(); core::mem::size_of::<rmnet_offload_engine_state>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_offload_engine_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_engine_state, roe_flow_pool)];
const _: [(); 5200] = [(); core::mem::offset_of!(rmnet_offload_engine_state, roe_nodes_used)];
const _: [(); 5201] = [(); core::mem::offset_of!(rmnet_offload_engine_state, roe_recycle_idx)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_flow {
    pub rof_flow_list: hlist_node, // offset=0
    pub rof_pkts: list_head, // offset=16
    pub rof_hdrs: rmnet_offload_header_info, // offset=32
    pub rof_hash_key: u32, // offset=84
    pub rof_len: u16, // offset=88
    _pad_0: [u8; 2],
    pub rof_tcp_seq: u32, // offset=92
    pub rof_gso_len: u16, // offset=96
    pub rof_pkts_held: u8, // offset=98
    _pad_1: [u8; 5],
}
unsafe impl Sync for rmnet_offload_flow {}
const _: [(); 104] = [(); core::mem::size_of::<rmnet_offload_flow>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_offload_flow>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_flow_list)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_pkts)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_hdrs)];
const _: [(); 84] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_hash_key)];
const _: [(); 88] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_len)];
const _: [(); 92] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_tcp_seq)];
const _: [(); 96] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_gso_len)];
const _: [(); 98] = [(); core::mem::offset_of!(rmnet_offload_flow, rof_pkts_held)];

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_header_info {
    pub roh_sport: u16, // offset=0
    pub roh_dport: u16, // offset=2
    pub roh_saddr4: u32, // offset=4
    _pad_0: [u8; 12],
    pub roh_daddr4: u32, // offset=20
    _pad_1: [u8; 12],
    pub roh_ip_ttl: u8, // offset=36
    pub roh_ip_tos: u8, // offset=37
    pub roh_ip_frag_off: u16, // offset=38
    pub roh_tcp_seq: u32, // offset=40
    pub roh_ip_len: u16, // offset=44
    pub roh_trans_len: u16, // offset=46
    pub roh_ip_proto: u8, // offset=48
    pub roh_trans_proto: u8, // offset=49
    _pad_2: [u8; 2],
}
unsafe impl Sync for rmnet_offload_header_info {}
impl rmnet_offload_header_info {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_roh_daddr6(this: *mut Self) -> *mut [u32; 4] {
        (this as *mut u8).add(20) as *mut [u32; 4]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_roh_daddr6(this: *const Self) -> [u32; 4] {
        core::ptr::read_unaligned((this as *const u8).add(20) as *const [u32; 4])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_roh_daddr6(this: *mut Self, __val: [u32; 4]) {
        core::ptr::write_unaligned((this as *mut u8).add(20) as *mut [u32; 4], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_roh_flag_word(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(36) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_roh_flag_word(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(36) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_roh_flag_word(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(36) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_roh_saddr6(this: *mut Self) -> *mut [u32; 4] {
        (this as *mut u8).add(4) as *mut [u32; 4]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_roh_saddr6(this: *const Self) -> [u32; 4] {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const [u32; 4])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_roh_saddr6(this: *mut Self, __val: [u32; 4]) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut [u32; 4], __val);
    }
}
const _: [(); 52] = [(); core::mem::size_of::<rmnet_offload_header_info>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_offload_header_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_sport)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_dport)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_saddr4)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_daddr4)];
const _: [(); 36] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_ip_ttl)];
const _: [(); 37] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_ip_tos)];
const _: [(); 38] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_ip_frag_off)];
const _: [(); 40] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_tcp_seq)];
const _: [(); 44] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_ip_len)];
const _: [(); 46] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_trans_len)];
const _: [(); 48] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_ip_proto)];
const _: [(); 49] = [(); core::mem::offset_of!(rmnet_offload_header_info, roh_trans_proto)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_info {
    pub roi_frag_desc: *mut rmnet_frag_descriptor, // offset=0
    pub roi_hdrs: rmnet_offload_header_info, // offset=8
    pub roi_hash_key: u32, // offset=60
    pub roi_payload_len: u16, // offset=64
    pub roi_first_pkt: bool, // offset=66
    pub roi_skip_hash: bool, // offset=67
    pub roi_len_mismatch: bool, // offset=68
    _pad_0: [u8; 3],
}
unsafe impl Sync for rmnet_offload_info {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_offload_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_offload_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_info, roi_frag_desc)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_offload_info, roi_hdrs)];
const _: [(); 60] = [(); core::mem::offset_of!(rmnet_offload_info, roi_hash_key)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_offload_info, roi_payload_len)];
const _: [(); 66] = [(); core::mem::offset_of!(rmnet_offload_info, roi_first_pkt)];
const _: [(); 67] = [(); core::mem::offset_of!(rmnet_offload_info, roi_skip_hash)];
const _: [(); 68] = [(); core::mem::offset_of!(rmnet_offload_info, roi_len_mismatch)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_iphdr {
    _pad_0: [u8; 1],
    pub roip_tos: u8, // offset=1
    pub roip_tot_len: u16, // offset=2
    pub roip_id: u16, // offset=4
    pub roip_frag_off: u16, // offset=6
    pub roip_ttl: u8, // offset=8
    pub roip_protocol: u8, // offset=9
    pub roip_check: u16, // offset=10
    pub roip_saddr: u32, // offset=12
    pub roip_daddr: u32, // offset=16
}
unsafe impl Sync for rmnet_offload_iphdr {}
impl rmnet_offload_iphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_roip_ihl(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_roip_ihl(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_roip_version(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_roip_version(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<rmnet_offload_iphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_offload_iphdr>()];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_tos)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_tot_len)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_id)];
const _: [(); 6] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_frag_off)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_ttl)];
const _: [(); 9] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_protocol)];
const _: [(); 10] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_check)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_saddr)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_offload_iphdr, roip_daddr)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_ipv6hdr {
    pub roipv6_flow_lbl: u32, // offset=0
    pub roipv6_payload_len: u16, // offset=4
    pub roipv6_nexthdr: u8, // offset=6
    pub roipv6_hop_limit: u8, // offset=7
    pub roipv6_saddr: [u32; 4], // offset=8
    pub roipv6_daddr: [u32; 4], // offset=24
}
unsafe impl Sync for rmnet_offload_ipv6hdr {}
const _: [(); 40] = [(); core::mem::size_of::<rmnet_offload_ipv6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_offload_ipv6hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_flow_lbl)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_payload_len)];
const _: [(); 6] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_nexthdr)];
const _: [(); 7] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_hop_limit)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_saddr)];
const _: [(); 24] = [(); core::mem::offset_of!(rmnet_offload_ipv6hdr, roipv6_daddr)];

// module-local | clang sizeof=5312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_state {
    pub core_port: *mut rmnet_port, // offset=0
    pub dl_marker_state: rmnet_offload_dl_marker_state, // offset=8
    pub powersave_ind: qmi_rmnet_ps_ind, // offset=64
    pub engine_state: rmnet_offload_engine_state, // offset=96
    pub rmnet_offload_vnd_count: u8, // offset=5304
    _pad_0: [u8; 7],
}
unsafe impl Sync for rmnet_offload_state {}
const _: [(); 5312] = [(); core::mem::size_of::<rmnet_offload_state>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_offload_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_state, core_port)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_offload_state, dl_marker_state)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_offload_state, powersave_ind)];
const _: [(); 96] = [(); core::mem::offset_of!(rmnet_offload_state, engine_state)];
const _: [(); 5304] = [(); core::mem::offset_of!(rmnet_offload_state, rmnet_offload_vnd_count)];

// module-local | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union rmnet_offload_tcp_opts {
    pub rotopt_tcp: rmnet_offload_tcphdr,
    pub rotopt_buf: [u8; 60],
    pub _kforge_size_pad: [u8; 60],
}
unsafe impl Sync for rmnet_offload_tcp_opts {}
const _: [(); 60] = [(); core::mem::size_of::<rmnet_offload_tcp_opts>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_offload_tcp_opts>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_tcphdr {
    pub rotcp_source: u16, // offset=0
    pub rotcp_dest: u16, // offset=2
    pub rotcp_seq: u32, // offset=4
    pub rotcp_ack: u32, // offset=8
    _pad_0: [u8; 1],
    pub rotcp_flags: u8, // offset=13
    pub rotcp_window: u16, // offset=14
    pub rotcp_check: u16, // offset=16
    pub rotcp_urg: u16, // offset=18
}
unsafe impl Sync for rmnet_offload_tcphdr {}
impl rmnet_offload_tcphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_rotcp_doff(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rotcp_doff(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rotcp_res(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rotcp_res(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<rmnet_offload_tcphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_offload_tcphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_source)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_dest)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_seq)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_ack)];
const _: [(); 13] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_flags)];
const _: [(); 14] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_window)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_check)];
const _: [(); 18] = [(); core::mem::offset_of!(rmnet_offload_tcphdr, rotcp_urg)];

// module-local | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_offload_udphdr {
    pub roudp_source: u16, // offset=0
    pub roudp_dest: u16, // offset=2
    pub roudp_len: u16, // offset=4
    pub roudp_check: u16, // offset=6
}
unsafe impl Sync for rmnet_offload_udphdr {}
const _: [(); 8] = [(); core::mem::size_of::<rmnet_offload_udphdr>()];
const _: [(); 2] = [(); core::mem::align_of::<rmnet_offload_udphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_offload_udphdr, roudp_source)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_offload_udphdr, roudp_dest)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_offload_udphdr, roudp_len)];
const _: [(); 6] = [(); core::mem::offset_of!(rmnet_offload_udphdr, roudp_check)];

// kernel-abi | clang sizeof=2872 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rmnet_port {
    _pad_0: [u8; 2872],
}
unsafe impl Sync for rmnet_port {}
const _: [(); 2872] = [(); core::mem::size_of::<rmnet_port>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_port>()];

// kernel-abi | clang sizeof=504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_priv {
    _pad_0: [u8; 8],
    pub real_dev: *mut net_device, // offset=8
    _pad_1: [u8; 488],
}
unsafe impl Sync for rmnet_priv {}
const _: [(); 504] = [(); core::mem::size_of::<rmnet_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv>()];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_priv, real_dev)];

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

