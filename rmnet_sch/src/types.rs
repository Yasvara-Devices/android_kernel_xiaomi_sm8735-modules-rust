// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET74e95d25df {
    pub DATARMNETb4180393e4: [DATARMNET93da852cc2; 4], // offset=0
}
unsafe impl Sync for DATARMNET74e95d25df {}
const _: [(); 160] = [(); core::mem::size_of::<DATARMNET74e95d25df>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET74e95d25df>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET74e95d25df, DATARMNETb4180393e4)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET93da852cc2 {
    pub q: qdisc_skb_head, // offset=0
    pub DATARMNET1de7b3d891: i32, // offset=24
    pub DATARMNETf9afebb887: i32, // offset=28
    pub DATARMNETb93c9b44d9: u32, // offset=32
    pub DATARMNET04fa439380: u32, // offset=36
}
unsafe impl Sync for DATARMNET93da852cc2 {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNET93da852cc2>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET93da852cc2>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET93da852cc2, q)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET93da852cc2, DATARMNET1de7b3d891)];
const _: [(); 28] = [(); core::mem::offset_of!(DATARMNET93da852cc2, DATARMNETf9afebb887)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET93da852cc2, DATARMNETb93c9b44d9)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNET93da852cc2, DATARMNET04fa439380)];

// kernel-abi | clang sizeof=384 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct Qdisc {
    _pad_0: [u8; 16],
    pub flags: u32, // offset=16
    _pad_1: [u8; 172],
    pub q: qdisc_skb_head, // offset=192
    _pad_2: [u8; 28],
    pub qstats: gnet_stats_queue, // offset=244
    _pad_3: [u8; 120],
    pub privdata: [i64; 0], // offset=384
}
unsafe impl Sync for Qdisc {}
const _: [(); 384] = [(); core::mem::size_of::<Qdisc>()];
const _: [(); 64] = [(); core::mem::align_of::<Qdisc>()];
const _: [(); 16] = [(); core::mem::offset_of!(Qdisc, flags)];
const _: [(); 192] = [(); core::mem::offset_of!(Qdisc, q)];
const _: [(); 244] = [(); core::mem::offset_of!(Qdisc, qstats)];
const _: [(); 384] = [(); core::mem::offset_of!(Qdisc, privdata)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Qdisc_ops {
    _pad_0: [u8; 16],
    pub id: [u8; 16], // offset=16
    pub priv_size: i32, // offset=32
    _pad_1: [u8; 4],
    pub enqueue: Option<unsafe extern "C" fn(*mut sk_buff, *mut Qdisc, *mut *mut sk_buff) -> i32>, // offset=40
    pub dequeue: Option<unsafe extern "C" fn(*mut Qdisc) -> *mut sk_buff>, // offset=48
    pub peek: Option<unsafe extern "C" fn(*mut Qdisc) -> *mut sk_buff>, // offset=56
    pub init: Option<unsafe extern "C" fn(*mut Qdisc, *mut nlattr, *mut netlink_ext_ack) -> i32>, // offset=64
    pub reset: Option<unsafe extern "C" fn(*mut Qdisc)>, // offset=72
    _pad_2: [u8; 24],
    pub change_tx_queue_len: Option<unsafe extern "C" fn(*mut Qdisc, u32) -> i32>, // offset=104
    _pad_3: [u8; 56],
    pub owner: *mut module, // offset=168
}
unsafe impl Sync for Qdisc_ops {}
const _: [(); 176] = [(); core::mem::size_of::<Qdisc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<Qdisc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(Qdisc_ops, id)];
const _: [(); 32] = [(); core::mem::offset_of!(Qdisc_ops, priv_size)];
const _: [(); 40] = [(); core::mem::offset_of!(Qdisc_ops, enqueue)];
const _: [(); 48] = [(); core::mem::offset_of!(Qdisc_ops, dequeue)];
const _: [(); 56] = [(); core::mem::offset_of!(Qdisc_ops, peek)];
const _: [(); 64] = [(); core::mem::offset_of!(Qdisc_ops, init)];
const _: [(); 72] = [(); core::mem::offset_of!(Qdisc_ops, reset)];
const _: [(); 104] = [(); core::mem::offset_of!(Qdisc_ops, change_tx_queue_len)];
const _: [(); 168] = [(); core::mem::offset_of!(Qdisc_ops, owner)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arr: *const kparam_array,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_86d3acaab0a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_86d3acaab0a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_86d3acaab0a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_86d3acaab0a9>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub priority: u32,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gnet_stats_queue {
    _pad_0: [u8; 4],
    pub backlog: u32, // offset=4
    _pad_1: [u8; 12],
}
unsafe impl Sync for gnet_stats_queue {}
const _: [(); 20] = [(); core::mem::size_of::<gnet_stats_queue>()];
const _: [(); 4] = [(); core::mem::align_of::<gnet_stats_queue>()];
const _: [(); 4] = [(); core::mem::offset_of!(gnet_stats_queue, backlog)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];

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
    _pad_0: [u8; 1264],
    pub tx_queue_len: u32, // offset=1264
    _pad_1: [u8; 1548],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 1264] = [(); core::mem::offset_of!(net_device, tx_queue_len)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_ext_ack {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_ext_ack {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_ext_ack>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_ext_ack>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdisc_skb_head {
    pub head: *mut sk_buff, // offset=0
    pub tail: *mut sk_buff, // offset=8
    pub qlen: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for qdisc_skb_head {}
const _: [(); 24] = [(); core::mem::size_of::<qdisc_skb_head>()];
const _: [(); 8] = [(); core::mem::align_of::<qdisc_skb_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdisc_skb_head, head)];
const _: [(); 8] = [(); core::mem::offset_of!(qdisc_skb_head, tail)];
const _: [(); 16] = [(); core::mem::offset_of!(qdisc_skb_head, qlen)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 140],
    pub priority: u32, // offset=140
    _pad_1: [u8; 88],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];

