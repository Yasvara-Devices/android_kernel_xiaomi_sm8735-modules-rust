// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_99b22cd5d592 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_99b22cd5d592 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_99b22cd5d592>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_99b22cd5d592>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_99b22cdda740 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_99b22cdda740 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_99b22cdda740>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_99b22cdda740>()];

// module-local | clang sizeof=640 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cld80211_nl_data {
    pub cld_ops: [cld_ops; 40], // offset=0
}
unsafe impl Sync for cld80211_nl_data {}
const _: [(); 640] = [(); core::mem::size_of::<cld80211_nl_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cld80211_nl_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cld80211_nl_data, cld_ops)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cld_ops {
    pub cb: Option<unsafe extern "C" fn(*const core::ffi::c_void, i32, *mut core::ffi::c_void, i32)>, // offset=0
    pub cb_ctx: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cld_ops {}
const _: [(); 16] = [(); core::mem::size_of::<cld_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cld_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cld_ops, cb)];
const _: [(); 8] = [(); core::mem::offset_of!(cld_ops, cb_ctx)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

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
    _pad_1: [u8; 2],
    pub n_mcgrps: u8, // offset=32
    _pad_2: [u8; 7],
    pub policy: *const nla_policy, // offset=40
    pub pre_doit: Option<unsafe extern "C" fn(*const genl_split_ops, *mut sk_buff, *mut genl_info) -> i32>, // offset=48
    pub post_doit: Option<unsafe extern "C" fn(*const genl_split_ops, *mut sk_buff, *mut genl_info)>, // offset=56
    _pad_3: [u8; 16],
    pub ops: *const genl_ops, // offset=80
    _pad_4: [u8; 16],
    pub mcgrps: *const genl_multicast_group, // offset=104
    pub module: *mut module, // offset=112
    _pad_5: [u8; 40],
}
unsafe impl Sync for genl_family {}
impl genl_family {
    #[inline(always)]
    pub const unsafe fn __bf_get_netnsok(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(28);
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
    pub const unsafe fn __bf_set_netnsok(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(28);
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
}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 24] = [(); core::mem::offset_of!(genl_family, maxattr)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_family, n_mcgrps)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_family, policy)];
const _: [(); 48] = [(); core::mem::offset_of!(genl_family, pre_doit)];
const _: [(); 56] = [(); core::mem::offset_of!(genl_family, post_doit)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(genl_family, mcgrps)];
const _: [(); 112] = [(); core::mem::offset_of!(genl_family, module)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_info {
    _pad_0: [u8; 4],
    pub snd_portid: u32, // offset=4
    _pad_1: [u8; 24],
    pub attrs: *mut *mut nlattr, // offset=32
    _pad_2: [u8; 8],
    pub user_ptr: [*mut core::ffi::c_void; 2], // offset=48
    _pad_3: [u8; 40],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(genl_info, snd_portid)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];
const _: [(); 48] = [(); core::mem::offset_of!(genl_info, user_ptr)];

// kernel-abi | clang sizeof=17 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_multicast_group {
    pub name: [u8; 16], // offset=0
    _pad_0: [u8; 1],
}
unsafe impl Sync for genl_multicast_group {}
const _: [(); 17] = [(); core::mem::size_of::<genl_multicast_group>()];
const _: [(); 1] = [(); core::mem::align_of::<genl_multicast_group>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_multicast_group, name)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_ops {
    pub doit: Option<unsafe extern "C" fn(*mut sk_buff, *mut genl_info) -> i32>, // offset=0
    _pad_0: [u8; 36],
    pub cmd: u8, // offset=44
    _pad_1: [u8; 1],
    pub flags: u8, // offset=46
    _pad_2: [u8; 1],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];
const _: [(); 46] = [(); core::mem::offset_of!(genl_ops, flags)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct genl_split_ops {
    _pad_0: [u8; 36],
    pub cmd: u8, // offset=36
    _pad_1: [u8; 3],
}
unsafe impl Sync for genl_split_ops {}
const _: [(); 40] = [(); core::mem::size_of::<genl_split_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_split_ops>()];
const _: [(); 36] = [(); core::mem::offset_of!(genl_split_ops, cmd)];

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
    _pad_0: [u8; 1],
    pub len: u16, // offset=2
    _pad_1: [u8; 12],
}
unsafe impl Sync for nla_policy {}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct nlattr {
    _pad_0: [u8; 4],
}
unsafe impl Sync for nlattr {}
const _: [(); 4] = [(); core::mem::size_of::<nlattr>()];
const _: [(); 2] = [(); core::mem::align_of::<nlattr>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 232],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];

