// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum ip_conntrack_info
pub const IP_CT_ESTABLISHED: u32 = 0 as u32;
pub const IP_CT_RELATED: u32 = 1 as u32;
pub const IP_CT_NEW: u32 = 2 as u32;
pub const IP_CT_IS_REPLY: u32 = 3 as u32;
pub const IP_CT_ESTABLISHED_REPLY: u32 = 3 as u32;
pub const IP_CT_RELATED_REPLY: u32 = 4 as u32;
pub const IP_CT_NUMBER: u32 = 5 as u32;
pub const IP_CT_UNTRACKED: u32 = 7 as u32;

// enum rx_handler_result
pub const RX_HANDLER_CONSUMED: u32 = 0 as u32;
pub const RX_HANDLER_ANOTHER: u32 = 1 as u32;
pub const RX_HANDLER_EXACT: u32 = 2 as u32;
pub const RX_HANDLER_PASS: u32 = 3 as u32;

// module-local | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET0ca9d8ead7 {
    pub DATARMNETdfe430c2d6: u32, // offset=0
    _pad_0: [u8; 12],
    pub DATARMNET2cb607d686: u32, // offset=16
    _pad_1: [u8; 12],
    pub DATARMNET0d956cc77a: u8, // offset=32
    _pad_2: [u8; 3],
}
unsafe impl Sync for DATARMNET0ca9d8ead7 {}
impl DATARMNET0ca9d8ead7 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET815cbb4bf5(this: *mut Self) -> *mut in6_addr {
        (this as *mut u8).add(0) as *mut in6_addr
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET815cbb4bf5(this: *const Self) -> in6_addr {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const in6_addr)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET815cbb4bf5(this: *mut Self, __val: in6_addr) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut in6_addr, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETc3f31215b7(this: *mut Self) -> *mut in6_addr {
        (this as *mut u8).add(16) as *mut in6_addr
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETc3f31215b7(this: *const Self) -> in6_addr {
        core::ptr::read_unaligned((this as *const u8).add(16) as *const in6_addr)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETc3f31215b7(this: *mut Self, __val: in6_addr) {
        core::ptr::write_unaligned((this as *mut u8).add(16) as *mut in6_addr, __val);
    }
}
const _: [(); 36] = [(); core::mem::size_of::<DATARMNET0ca9d8ead7>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET0ca9d8ead7>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET0ca9d8ead7, DATARMNETdfe430c2d6)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET0ca9d8ead7, DATARMNET2cb607d686)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET0ca9d8ead7, DATARMNET0d956cc77a)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET2f26f1d597 {
    pub DATARMNET190b4452e8: delayed_work, // offset=0
    pub DATARMNETcd94e0d3c7: bool, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for DATARMNET2f26f1d597 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNET2f26f1d597>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET2f26f1d597>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET2f26f1d597, DATARMNET190b4452e8)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET2f26f1d597, DATARMNETcd94e0d3c7)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET41b426061d {
    pub DATARMNETe8608dd267: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNET272c159b3c: notifier_block, // offset=32
    pub DATARMNET852d4d00e2: [u8; 16], // offset=56
    pub DATARMNET7ed5754a5c: DATARMNET8d3c2559ca, // offset=72
}
unsafe impl Sync for DATARMNET41b426061d {}
const _: [(); 104] = [(); core::mem::size_of::<DATARMNET41b426061d>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET41b426061d>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET41b426061d, DATARMNETe8608dd267)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET41b426061d, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET41b426061d, DATARMNET272c159b3c)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET41b426061d, DATARMNET852d4d00e2)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET41b426061d, DATARMNET7ed5754a5c)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET4f49486833 {
    pub DATARMNETe8608dd267: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNET54338da2ff: DATARMNET0ca9d8ead7, // offset=32
    _pad_0: [u8; 4],
    pub DATARMNET7ed5754a5c: *mut DATARMNET8d3c2559ca, // offset=72
    pub DATARMNET763f2e5fac: u64, // offset=80
    pub DATARMNET1717afebc7: bool, // offset=88
    _pad_1: [u8; 7],
}
unsafe impl Sync for DATARMNET4f49486833 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNET4f49486833>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET4f49486833>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNETe8608dd267)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNET54338da2ff)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNET7ed5754a5c)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNET763f2e5fac)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET4f49486833, DATARMNET1717afebc7)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET6f3b954709 {
    pub DATARMNETe8608dd267: hlist_node, // offset=0
    pub DATARMNET94b1f9ee09: spinlock, // offset=16
    _pad_0: [u8; 4],
    pub DATARMNET0f34bf3ea9: list_head, // offset=24
    pub DATARMNET28bfe9e6ad: callback_head, // offset=40
    pub DATARMNET54338da2ff: DATARMNETdadb4e2c65, // offset=56
    _pad_1: [u8; 4],
    pub DATARMNET7ed5754a5c: *mut DATARMNET8d3c2559ca, // offset=104
    pub DATARMNET763f2e5fac: u64, // offset=112
    pub DATARMNET1717afebc7: bool, // offset=120
    _pad_2: [u8; 7],
}
unsafe impl Sync for DATARMNET6f3b954709 {}
const _: [(); 128] = [(); core::mem::size_of::<DATARMNET6f3b954709>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET6f3b954709>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNETe8608dd267)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET94b1f9ee09)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET0f34bf3ea9)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET28bfe9e6ad)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET54338da2ff)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET7ed5754a5c)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET763f2e5fac)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET6f3b954709, DATARMNET1717afebc7)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET745f724205 {
    pub DATARMNETe8608dd267: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNET54338da2ff: DATARMNETb89ecedefc, // offset=32
}
unsafe impl Sync for DATARMNET745f724205 {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNET745f724205>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET745f724205>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET745f724205, DATARMNETe8608dd267)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET745f724205, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET745f724205, DATARMNET54338da2ff)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET8d3c2559ca {
    pub DATARMNET57656f6f2f: *mut net_device, // offset=0
    pub DATARMNET0dc14167a1: u32, // offset=8
    _pad_0: [u8; 12],
    pub DATARMNET0d956cc77a: u8, // offset=24
    pub DATARMNET9954a624ac: u8, // offset=25
    _pad_1: [u8; 6],
}
unsafe impl Sync for DATARMNET8d3c2559ca {}
impl DATARMNET8d3c2559ca {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET5700daac01(this: *mut Self) -> *mut in6_addr {
        (this as *mut u8).add(8) as *mut in6_addr
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET5700daac01(this: *const Self) -> in6_addr {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const in6_addr)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET5700daac01(this: *mut Self, __val: in6_addr) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut in6_addr, __val);
    }
}
const _: [(); 32] = [(); core::mem::size_of::<DATARMNET8d3c2559ca>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET8d3c2559ca>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET8d3c2559ca, DATARMNET57656f6f2f)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET8d3c2559ca, DATARMNET0dc14167a1)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET8d3c2559ca, DATARMNET0d956cc77a)];
const _: [(); 25] = [(); core::mem::offset_of!(DATARMNET8d3c2559ca, DATARMNET9954a624ac)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETb89ecedefc {
    pub DATARMNET906b2ee561: u32, // offset=0
    pub DATARMNET0d956cc77a: u8, // offset=4
    pub DATARMNET4924e79411: u8, // offset=5
    _pad_0: [u8; 2],
}
unsafe impl Sync for DATARMNETb89ecedefc {}
impl DATARMNETb89ecedefc {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETf0d9de7e2f(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETf0d9de7e2f(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETf0d9de7e2f(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNETb89ecedefc>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETb89ecedefc>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETb89ecedefc, DATARMNET906b2ee561)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETb89ecedefc, DATARMNET0d956cc77a)];
const _: [(); 5] = [(); core::mem::offset_of!(DATARMNETb89ecedefc, DATARMNET4924e79411)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETda06413d0d {
    pub DATARMNETe8608dd267: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNETf0d9de7e2f: u16, // offset=32
    _pad_0: [u8; 6],
}
unsafe impl Sync for DATARMNETda06413d0d {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNETda06413d0d>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETda06413d0d>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETda06413d0d, DATARMNETe8608dd267)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETda06413d0d, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETda06413d0d, DATARMNETf0d9de7e2f)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETdadb4e2c65 {
    pub DATARMNETdfe430c2d6: u32, // offset=0
    _pad_0: [u8; 12],
    pub DATARMNET2cb607d686: u32, // offset=16
    _pad_1: [u8; 12],
    pub id: u32, // offset=32
    pub DATARMNET611d08d671: u16, // offset=36
    pub DATARMNETb65c469a15: u16, // offset=38
    pub DATARMNET0d956cc77a: u8, // offset=40
    _pad_2: [u8; 3],
}
unsafe impl Sync for DATARMNETdadb4e2c65 {}
impl DATARMNETdadb4e2c65 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET815cbb4bf5(this: *mut Self) -> *mut in6_addr {
        (this as *mut u8).add(0) as *mut in6_addr
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET815cbb4bf5(this: *const Self) -> in6_addr {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const in6_addr)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET815cbb4bf5(this: *mut Self, __val: in6_addr) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut in6_addr, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETc3f31215b7(this: *mut Self) -> *mut in6_addr {
        (this as *mut u8).add(16) as *mut in6_addr
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETc3f31215b7(this: *const Self) -> in6_addr {
        core::ptr::read_unaligned((this as *const u8).add(16) as *const in6_addr)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETc3f31215b7(this: *mut Self, __val: in6_addr) {
        core::ptr::write_unaligned((this as *mut u8).add(16) as *mut in6_addr, __val);
    }
}
const _: [(); 44] = [(); core::mem::size_of::<DATARMNETdadb4e2c65>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETdadb4e2c65>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, DATARMNETdfe430c2d6)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, DATARMNET2cb607d686)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, id)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, DATARMNET611d08d671)];
const _: [(); 38] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, DATARMNETb65c469a15)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNETdadb4e2c65, DATARMNET0d956cc77a)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETe117226f58 {
    pub DATARMNET815cbb4bf5: in6_addr, // offset=0
    pub DATARMNETc3f31215b7: in6_addr, // offset=16
    pub DATARMNET08e913477e: u16, // offset=32
    pub DATARMNETda7f7fa492: u16, // offset=34
    pub DATARMNET0d956cc77a: u8, // offset=36
    _pad_0: [u8; 3],
}
unsafe impl Sync for DATARMNETe117226f58 {}
impl DATARMNETe117226f58 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET2cb607d686(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(16) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET2cb607d686(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(16) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET2cb607d686(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(16) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETdfe430c2d6(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETdfe430c2d6(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETdfe430c2d6(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNETe117226f58>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETe117226f58>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETe117226f58, DATARMNET815cbb4bf5)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETe117226f58, DATARMNETc3f31215b7)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETe117226f58, DATARMNET08e913477e)];
const _: [(); 34] = [(); core::mem::offset_of!(DATARMNETe117226f58, DATARMNETda7f7fa492)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETe117226f58, DATARMNET0d956cc77a)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETeb4a7e58d8 {
    pub DATARMNET190b4452e8: delayed_work, // offset=0
    pub DATARMNETcd94e0d3c7: bool, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for DATARMNETeb4a7e58d8 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNETeb4a7e58d8>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETeb4a7e58d8>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETeb4a7e58d8, DATARMNET190b4452e8)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNETeb4a7e58d8, DATARMNETcd94e0d3c7)];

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

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_1099f27379d8 {
    pub __val: *mut DATARMNETe117226f58,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_1099f27379d8 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_1099f27379d8>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_1099f27379d8>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_26c010a9f5a3 {
    pub daddr: u32,
    pub saddr: u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_26c010a9f5a3 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_26c010a9f5a3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_26c010a9f5a3>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_3999f78c6574 {
    pub __val: *mut DATARMNETe117226f58,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_3999f78c6574 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_3999f78c6574>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_3999f78c6574>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_748cf16c1230 {
    pub next: *mut sk_buff,
    pub prev: *mut sk_buff,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_748cf16c1230 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_748cf16c1230>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_748cf16c1230>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7f38dc1f68fc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7f38dc1f68fc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7f38dc1f68fc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7f38dc1f68fc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7f38dc2b2381 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7f38dc2b2381 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7f38dc2b2381>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7f38dc2b2381>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7fbaa5d737fd {
    _pad_0: [u8; 16],
    pub dev: *mut net_device, // offset=16
}
unsafe impl Sync for __anon_rec_7fbaa5d737fd {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_7fbaa5d737fd>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7fbaa5d737fd>()];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_7fbaa5d737fd, dev)];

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
pub struct __anon_rec_966e2bb706f5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_966e2bb706f5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_966e2bb706f5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_966e2bb706f5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_966e2bbb72a3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_966e2bbb72a3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_966e2bbb72a3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_966e2bbb72a3>()];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_a37603041cae {
    pub daddr: in6_addr,
    pub saddr: in6_addr,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __anon_rec_a37603041cae {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_a37603041cae>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_a37603041cae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_be10b2258d61 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_be10b2258d61 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_be10b2258d61>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_be10b2258d61>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bf9ddf858670 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bf9ddf858670 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bf9ddf858670>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bf9ddf858670>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_caa1bdb3535e {
    pub u6_addr32: [u32; 4],
    pub u6_addr8: [u8; 16],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_caa1bdb3535e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_caa1bdb3535e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_caa1bdb3535e>()];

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

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub protocol: u16,
    pub priority: u32,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
impl __anon_rec_fc4048c2939f {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_summed(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_summed(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_feec10d386c3 {
    _pad_0: [u8; 8],
    pub csum: u32, // offset=8
    _pad_1: [u8; 24],
    pub mark: u32, // offset=36
    _pad_2: [u8; 16],
}
unsafe impl Sync for __anon_rec_feec10d386c3 {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_feec10d386c3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_feec10d386c3>()];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_feec10d386c3, csum)];
const _: [(); 36] = [(); core::mem::offset_of!(__anon_rec_feec10d386c3, mark)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct callback_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for callback_head {}
const _: [(); 16] = [(); core::mem::size_of::<callback_head>()];
const _: [(); 8] = [(); core::mem::align_of::<callback_head>()];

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

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dst_entry {
    _pad_0: [u8; 136],
}
unsafe impl Sync for dst_entry {}
const _: [(); 136] = [(); core::mem::size_of::<dst_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<dst_entry>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct flowi {
    _pad_0: [u8; 88],
}
unsafe impl Sync for flowi {}
const _: [(); 88] = [(); core::mem::size_of::<flowi>()];
const _: [(); 8] = [(); core::mem::align_of::<flowi>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flowi4 {
    pub __fl_common: flowi_common, // offset=0
    pub saddr: u32, // offset=40
    pub daddr: u32, // offset=44
    _pad_0: [u8; 8],
}
unsafe impl Sync for flowi4 {}
const _: [(); 56] = [(); core::mem::size_of::<flowi4>()];
const _: [(); 8] = [(); core::mem::align_of::<flowi4>()];
const _: [(); 0] = [(); core::mem::offset_of!(flowi4, __fl_common)];
const _: [(); 40] = [(); core::mem::offset_of!(flowi4, saddr)];
const _: [(); 44] = [(); core::mem::offset_of!(flowi4, daddr)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flowi6 {
    pub __fl_common: flowi_common, // offset=0
    pub daddr: in6_addr, // offset=40
    pub saddr: in6_addr, // offset=56
    _pad_0: [u8; 16],
}
unsafe impl Sync for flowi6 {}
const _: [(); 88] = [(); core::mem::size_of::<flowi6>()];
const _: [(); 8] = [(); core::mem::align_of::<flowi6>()];
const _: [(); 0] = [(); core::mem::offset_of!(flowi6, __fl_common)];
const _: [(); 40] = [(); core::mem::offset_of!(flowi6, daddr)];
const _: [(); 56] = [(); core::mem::offset_of!(flowi6, saddr)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct flowi_common {
    pub flowic_oif: i32, // offset=0
    _pad_0: [u8; 15],
    pub flowic_flags: u8, // offset=19
    _pad_1: [u8; 20],
}
unsafe impl Sync for flowi_common {}
const _: [(); 40] = [(); core::mem::size_of::<flowi_common>()];
const _: [(); 8] = [(); core::mem::align_of::<flowi_common>()];
const _: [(); 0] = [(); core::mem::offset_of!(flowi_common, flowic_oif)];
const _: [(); 19] = [(); core::mem::offset_of!(flowi_common, flowic_flags)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct frag_hdr {
    _pad_0: [u8; 2],
    pub frag_off: u16, // offset=2
    pub identification: u32, // offset=4
}
unsafe impl Sync for frag_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<frag_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<frag_hdr>()];
const _: [(); 2] = [(); core::mem::offset_of!(frag_hdr, frag_off)];
const _: [(); 4] = [(); core::mem::offset_of!(frag_hdr, identification)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_family {
    _pad_0: [u8; 4],
    pub name: [u8; 16], // offset=4
    pub version: u32, // offset=20
    pub maxattr: u32, // offset=24
    _pad_1: [u8; 1],
    pub n_ops: u8, // offset=29
    _pad_2: [u8; 10],
    pub policy: *const nla_policy, // offset=40
    _pad_3: [u8; 32],
    pub ops: *const genl_ops, // offset=80
    _pad_4: [u8; 72],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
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
    _pad_1: [u8; 56],
    pub extack: *mut netlink_ext_ack, // offset=96
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];
const _: [(); 96] = [(); core::mem::offset_of!(genl_info, extack)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct header_ops {
    _pad_0: [u8; 48],
}
unsafe impl Sync for header_ops {}
const _: [(); 48] = [(); core::mem::size_of::<header_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<header_ops>()];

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

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct in6_addr {
    pub in6_u: __anon_rec_caa1bdb3535e, // offset=0
}
unsafe impl Sync for in6_addr {}
const _: [(); 16] = [(); core::mem::size_of::<in6_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<in6_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(in6_addr, in6_u)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ip_esp_hdr {
    pub spi: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for ip_esp_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<ip_esp_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ip_esp_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ip_esp_hdr, spi)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iphdr {
    _pad_0: [u8; 2],
    pub tot_len: u16, // offset=2
    pub id: u16, // offset=4
    pub frag_off: u16, // offset=6
    _pad_1: [u8; 1],
    pub protocol: u8, // offset=9
    pub check: u16, // offset=10
    pub saddr: u32, // offset=12
    pub daddr: u32, // offset=16
}
unsafe impl Sync for iphdr {}
impl iphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_ihl(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_ihl(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_version(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_version(this: *mut Self, __val: u8) {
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
const _: [(); 20] = [(); core::mem::size_of::<iphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<iphdr>()];
const _: [(); 2] = [(); core::mem::offset_of!(iphdr, tot_len)];
const _: [(); 4] = [(); core::mem::offset_of!(iphdr, id)];
const _: [(); 6] = [(); core::mem::offset_of!(iphdr, frag_off)];
const _: [(); 9] = [(); core::mem::offset_of!(iphdr, protocol)];
const _: [(); 10] = [(); core::mem::offset_of!(iphdr, check)];
const _: [(); 12] = [(); core::mem::offset_of!(iphdr, saddr)];
const _: [(); 16] = [(); core::mem::offset_of!(iphdr, daddr)];

// kernel-abi | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ipv6_opt_hdr {
    pub nexthdr: u8, // offset=0
    pub hdrlen: u8, // offset=1
}
unsafe impl Sync for ipv6_opt_hdr {}
const _: [(); 2] = [(); core::mem::size_of::<ipv6_opt_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<ipv6_opt_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipv6_opt_hdr, nexthdr)];
const _: [(); 1] = [(); core::mem::offset_of!(ipv6_opt_hdr, hdrlen)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipv6_rt_hdr {
    _pad_0: [u8; 3],
    pub segments_left: u8, // offset=3
}
unsafe impl Sync for ipv6_rt_hdr {}
const _: [(); 4] = [(); core::mem::size_of::<ipv6_rt_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<ipv6_rt_hdr>()];
const _: [(); 3] = [(); core::mem::offset_of!(ipv6_rt_hdr, segments_left)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipv6hdr {
    _pad_0: [u8; 4],
    pub payload_len: u16, // offset=4
    pub nexthdr: u8, // offset=6
    _pad_1: [u8; 1],
    pub saddr: in6_addr, // offset=8
    pub daddr: in6_addr, // offset=24
}
unsafe impl Sync for ipv6hdr {}
impl ipv6hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_version(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_version(this: *mut Self, __val: u8) {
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
const _: [(); 40] = [(); core::mem::size_of::<ipv6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipv6hdr>()];
const _: [(); 4] = [(); core::mem::offset_of!(ipv6hdr, payload_len)];
const _: [(); 6] = [(); core::mem::offset_of!(ipv6hdr, nexthdr)];
const _: [(); 8] = [(); core::mem::offset_of!(ipv6hdr, saddr)];
const _: [(); 24] = [(); core::mem::offset_of!(ipv6hdr, daddr)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kvfree_rcu_head {
    _pad_0: [u8; 8],
}
unsafe impl Sync for kvfree_rcu_head {}
const _: [(); 8] = [(); core::mem::size_of::<kvfree_rcu_head>()];
const _: [(); 8] = [(); core::mem::align_of::<kvfree_rcu_head>()];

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

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct neighbour {
    _pad_0: [u8; 384],
    pub dev: *mut net_device, // offset=384
}
unsafe impl Sync for neighbour {}
const _: [(); 392] = [(); core::mem::size_of::<neighbour>()];
const _: [(); 8] = [(); core::mem::align_of::<neighbour>()];
const _: [(); 384] = [(); core::mem::offset_of!(neighbour, dev)];

// kernel-abi | clang sizeof=4544 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net {
    _pad_0: [u8; 4544],
}
unsafe impl Sync for net {}
const _: [(); 4544] = [(); core::mem::size_of::<net>()];
const _: [(); 64] = [(); core::mem::align_of::<net>()];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 16],
    pub header_ops: *const header_ops, // offset=16
    _pad_1: [u8; 200],
    pub ifindex: i32, // offset=224
    _pad_2: [u8; 52],
    pub name: [u8; 16], // offset=280
    _pad_3: [u8; 2520],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(net_device, header_ops)];
const _: [(); 224] = [(); core::mem::offset_of!(net_device, ifindex)];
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

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct netlink_ext_ack {
    pub _msg: *const u8, // offset=0
    _pad_0: [u8; 120],
}
unsafe impl Sync for netlink_ext_ack {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_ext_ack>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_ext_ack>()];
const _: [(); 0] = [(); core::mem::offset_of!(netlink_ext_ack, _msg)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct nf_conn {
    _pad_0: [u8; 248],
}
unsafe impl Sync for nf_conn {}
const _: [(); 248] = [(); core::mem::size_of::<nf_conn>()];
const _: [(); 8] = [(); core::mem::align_of::<nf_conn>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    pub validation_type: u8, // offset=1
    pub len: u16, // offset=2
    _pad_0: [u8; 4],
    pub nested_policy: *const nla_policy, // offset=8
}
unsafe impl Sync for nla_policy {}
impl nla_policy {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_max(this: *mut Self) -> *mut i16 {
        (this as *mut u8).add(10) as *mut i16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_max(this: *const Self) -> i16 {
        core::ptr::read_unaligned((this as *const u8).add(10) as *const i16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_max(this: *mut Self, __val: i16) {
        core::ptr::write_unaligned((this as *mut u8).add(10) as *mut i16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_min(this: *mut Self) -> *mut i16 {
        (this as *mut u8).add(8) as *mut i16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_min(this: *const Self) -> i16 {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const i16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_min(this: *mut Self, __val: i16) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut i16, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(nla_policy, validation_type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];
const _: [(); 8] = [(); core::mem::offset_of!(nla_policy, nested_policy)];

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
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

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

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtable {
    pub dst: dst_entry, // offset=0
    _pad_0: [u8; 40],
}
unsafe impl Sync for rtable {}
const _: [(); 176] = [(); core::mem::size_of::<rtable>()];
const _: [(); 8] = [(); core::mem::align_of::<rtable>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtable, dst)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    pub next: *mut sk_buff, // offset=0
    pub prev: *mut sk_buff, // offset=8
    pub dev: *mut net_device, // offset=16
    _pad_0: [u8; 88],
    pub len: u32, // offset=112
    _pad_1: [u8; 20],
    pub csum: u32, // offset=136
    pub priority: u32, // offset=140
    _pad_2: [u8; 20],
    pub mark: u32, // offset=164
    _pad_3: [u8; 8],
    pub protocol: u16, // offset=176
    _pad_4: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_5: [u8; 16],
}
unsafe impl Sync for sk_buff {}
impl sk_buff {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_summed(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_summed(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_list(this: *mut Self) -> *mut list_head {
        (this as *mut u8).add(0) as *mut list_head
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_list(this: *const Self) -> list_head {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const list_head)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_list(this: *mut Self, __val: list_head) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut list_head, __val);
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(128);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 0] = [(); core::mem::offset_of!(sk_buff, next)];
const _: [(); 8] = [(); core::mem::offset_of!(sk_buff, prev)];
const _: [(); 16] = [(); core::mem::offset_of!(sk_buff, dev)];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 136] = [(); core::mem::offset_of!(sk_buff, csum)];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];
const _: [(); 164] = [(); core::mem::offset_of!(sk_buff, mark)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct skb_shared_info {
    _pad_0: [u8; 28],
    pub tskey: u32, // offset=28
    _pad_1: [u8; 288],
}
unsafe impl Sync for skb_shared_info {}
const _: [(); 320] = [(); core::mem::size_of::<skb_shared_info>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_info>()];
const _: [(); 28] = [(); core::mem::offset_of!(skb_shared_info, tskey)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock {
    _pad_0: [u8; 800],
}
unsafe impl Sync for sock {}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];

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

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union tcp_word_hdr {
    pub words: [u32; 5],
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for tcp_word_hdr {}
const _: [(); 20] = [(); core::mem::size_of::<tcp_word_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcp_word_hdr>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct tcphdr {
    _pad_0: [u8; 16],
    pub check: u16, // offset=16
    _pad_1: [u8; 2],
}
unsafe impl Sync for tcphdr {}
impl tcphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_doff(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_doff(this: *mut Self, __val: u16) {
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
}
const _: [(); 20] = [(); core::mem::size_of::<tcphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcphdr>()];
const _: [(); 16] = [(); core::mem::offset_of!(tcphdr, check)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct udphdr {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    _pad_0: [u8; 4],
}
unsafe impl Sync for udphdr {}
const _: [(); 8] = [(); core::mem::size_of::<udphdr>()];
const _: [(); 2] = [(); core::mem::align_of::<udphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(udphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(udphdr, dest)];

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

