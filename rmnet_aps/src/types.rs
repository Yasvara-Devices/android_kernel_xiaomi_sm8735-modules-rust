// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET15bcb4844b {
    pub cmd: u32, // offset=0
    pub DATARMNETe65883bfce: u32, // offset=4
    pub DATARMNETbb588401ec: u32, // offset=8
}
unsafe impl Sync for DATARMNET15bcb4844b {}
const _: [(); 12] = [(); core::mem::size_of::<DATARMNET15bcb4844b>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET15bcb4844b>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET15bcb4844b, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET15bcb4844b, DATARMNETe65883bfce)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET15bcb4844b, DATARMNETbb588401ec)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET321b555862 {
    pub DATARMNET46c1c4375f: list_head, // offset=0
    pub DATARMNET54338da2ff: genl_info, // offset=16
    pub tx_id: u32, // offset=120
    _pad_0: [u8; 4],
    pub expires: u64, // offset=128
}
unsafe impl Sync for DATARMNET321b555862 {}
const _: [(); 136] = [(); core::mem::size_of::<DATARMNET321b555862>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET321b555862>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET321b555862, DATARMNET46c1c4375f)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET321b555862, DATARMNET54338da2ff)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET321b555862, tx_id)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNET321b555862, expires)];

// module-local | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET548caa01db {
    pub DATARMNET9eab1e957c: qmap_cmd_hdr, // offset=0
    pub DATARMNETde8ef6e56a: u8, // offset=12
    pub DATARMNET6f031e7934: u8, // offset=13
    pub DATARMNET08e1628d23: u8, // offset=14
    pub len: u8, // offset=15
    pub DATARMNETa960d37cad: [u32; 8], // offset=16
}
unsafe impl Sync for DATARMNET548caa01db {}
const _: [(); 48] = [(); core::mem::size_of::<DATARMNET548caa01db>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET548caa01db>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET548caa01db, DATARMNET9eab1e957c)];
const _: [(); 12] = [(); core::mem::offset_of!(DATARMNET548caa01db, DATARMNETde8ef6e56a)];
const _: [(); 13] = [(); core::mem::offset_of!(DATARMNET548caa01db, DATARMNET6f031e7934)];
const _: [(); 14] = [(); core::mem::offset_of!(DATARMNET548caa01db, DATARMNET08e1628d23)];
const _: [(); 15] = [(); core::mem::offset_of!(DATARMNET548caa01db, len)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET548caa01db, DATARMNETa960d37cad)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET5d4139d9d7 {
    pub cmd: u32, // offset=0
    pub DATARMNETbb588401ec: u32, // offset=4
    pub DATARMNET655f822a62: u32, // offset=8
    pub ifindex: u32, // offset=12
    pub DATARMNET6c2cba039d: u8, // offset=16
    pub DATARMNET626c626b74: u8, // offset=17
    pub DATARMNET40bb1d945b: u8, // offset=18
    pub DATARMNETecca9147fd: u8, // offset=19
}
unsafe impl Sync for DATARMNET5d4139d9d7 {}
const _: [(); 20] = [(); core::mem::size_of::<DATARMNET5d4139d9d7>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET5d4139d9d7>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNETbb588401ec)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNET655f822a62)];
const _: [(); 12] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, ifindex)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNET6c2cba039d)];
const _: [(); 17] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNET626c626b74)];
const _: [(); 18] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNET40bb1d945b)];
const _: [(); 19] = [(); core::mem::offset_of!(DATARMNET5d4139d9d7, DATARMNETecca9147fd)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET6d4c22c781 {
    pub sport: u16, // offset=0
    pub dport: u16, // offset=2
}
unsafe impl Sync for DATARMNET6d4c22c781 {}
const _: [(); 4] = [(); core::mem::size_of::<DATARMNET6d4c22c781>()];
const _: [(); 2] = [(); core::mem::align_of::<DATARMNET6d4c22c781>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET6d4c22c781, sport)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNET6d4c22c781, dport)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET6fd48c33f6 {
    pub DATARMNET28bfe9e6ad: callback_head, // offset=0
    pub DATARMNET14c01d3877: list_head, // offset=16
    pub DATARMNETed4d7b4a3c: list_head, // offset=32
    pub DATARMNET54338da2ff: DATARMNET5d4139d9d7, // offset=48
    _pad_0: [u8; 4],
    pub DATARMNET8f197b20f6: *mut DATARMNETb356c61ad6, // offset=72
    pub DATARMNET556cdfb5eb: u32, // offset=80
    pub DATARMNETee01ad514b: u32, // offset=84
    pub expires: u64, // offset=88
    pub DATARMNETa27e524d8a: u64, // offset=96
    pub DATARMNET626c626b74: bool, // offset=104
    pub DATARMNET40bb1d945b: bool, // offset=105
    _pad_1: [u8; 6],
}
unsafe impl Sync for DATARMNET6fd48c33f6 {}
const _: [(); 112] = [(); core::mem::size_of::<DATARMNET6fd48c33f6>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET6fd48c33f6>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET28bfe9e6ad)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET14c01d3877)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNETed4d7b4a3c)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET54338da2ff)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET8f197b20f6)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET556cdfb5eb)];
const _: [(); 84] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNETee01ad514b)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, expires)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNETa27e524d8a)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET626c626b74)];
const _: [(); 105] = [(); core::mem::offset_of!(DATARMNET6fd48c33f6, DATARMNET40bb1d945b)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET758277d429 {
    pub DATARMNET91119c34ed: u8, // offset=0
    pub DATARMNETecca9147fd: [u8; 7], // offset=1
    pub DATARMNETac8d594fb6: *mut DATARMNETc4743b996e, // offset=8
}
unsafe impl Sync for DATARMNET758277d429 {}
const _: [(); 16] = [(); core::mem::size_of::<DATARMNET758277d429>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET758277d429>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET758277d429, DATARMNET91119c34ed)];
const _: [(); 1] = [(); core::mem::offset_of!(DATARMNET758277d429, DATARMNETecca9147fd)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET758277d429, DATARMNETac8d594fb6)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET797a5b1493 {
    pub ifindex: u32, // offset=0
    _pad_0: [u8; 4],
    pub DATARMNET9c9a589dce: u64, // offset=8
    pub DATARMNETc277c62678: u32, // offset=16
    pub DATARMNETecca9147fd: [u32; 8], // offset=20
    _pad_1: [u8; 4],
}
unsafe impl Sync for DATARMNET797a5b1493 {}
const _: [(); 56] = [(); core::mem::size_of::<DATARMNET797a5b1493>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET797a5b1493>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET797a5b1493, ifindex)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET797a5b1493, DATARMNET9c9a589dce)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET797a5b1493, DATARMNETc277c62678)];
const _: [(); 20] = [(); core::mem::offset_of!(DATARMNET797a5b1493, DATARMNETecca9147fd)];

// module-local | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET7fb3ee4333 {
    pub mux_id: u8, // offset=0
    pub DATARMNET6f031e7934: u8, // offset=1
    pub DATARMNET08e1628d23: u8, // offset=2
    pub len: u8, // offset=3
    pub DATARMNETa960d37cad: [u32; 8], // offset=4
}
unsafe impl Sync for DATARMNET7fb3ee4333 {}
const _: [(); 36] = [(); core::mem::size_of::<DATARMNET7fb3ee4333>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET7fb3ee4333>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET7fb3ee4333, mux_id)];
const _: [(); 1] = [(); core::mem::offset_of!(DATARMNET7fb3ee4333, DATARMNET6f031e7934)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNET7fb3ee4333, DATARMNET08e1628d23)];
const _: [(); 3] = [(); core::mem::offset_of!(DATARMNET7fb3ee4333, len)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET7fb3ee4333, DATARMNETa960d37cad)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET837f670f1d {
    pub DATARMNET763f2e5fac: i64, // offset=0
    pub DATARMNET5fe4c722a8: DATARMNETf21ed5deb4, // offset=8
}
unsafe impl Sync for DATARMNET837f670f1d {}
const _: [(); 56] = [(); core::mem::size_of::<DATARMNET837f670f1d>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET837f670f1d>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET837f670f1d, DATARMNET763f2e5fac)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET837f670f1d, DATARMNET5fe4c722a8)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET9a727f81bc {
    pub ifindex: u32, // offset=0
    pub DATARMNETecca9147fd: [u32; 7], // offset=4
}
unsafe impl Sync for DATARMNET9a727f81bc {}
const _: [(); 32] = [(); core::mem::size_of::<DATARMNET9a727f81bc>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET9a727f81bc>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET9a727f81bc, ifindex)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET9a727f81bc, DATARMNETecca9147fd)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETb356c61ad6 {
    pub DATARMNET28bfe9e6ad: callback_head, // offset=0
    pub DATARMNET54338da2ff: DATARMNETd51e57e3f4, // offset=16
}
unsafe impl Sync for DATARMNETb356c61ad6 {}
const _: [(); 144] = [(); core::mem::size_of::<DATARMNETb356c61ad6>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETb356c61ad6>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETb356c61ad6, DATARMNET28bfe9e6ad)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETb356c61ad6, DATARMNET54338da2ff)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETc4743b996e {
    pub DATARMNET28bfe9e6ad: callback_head, // offset=0
    pub DATARMNET46c1c4375f: list_head, // offset=16
}
unsafe impl Sync for DATARMNETc4743b996e {}
const _: [(); 32] = [(); core::mem::size_of::<DATARMNETc4743b996e>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETc4743b996e>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETc4743b996e, DATARMNET28bfe9e6ad)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETc4743b996e, DATARMNET46c1c4375f)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETca79857d4a {
    pub cmd: u32, // offset=0
    pub DATARMNETe65883bfce: u32, // offset=4
    pub DATARMNETbb588401ec: u32, // offset=8
}
unsafe impl Sync for DATARMNETca79857d4a {}
const _: [(); 12] = [(); core::mem::size_of::<DATARMNETca79857d4a>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETca79857d4a>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETca79857d4a, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETca79857d4a, DATARMNETe65883bfce)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETca79857d4a, DATARMNETbb588401ec)];

// module-local | clang sizeof=128 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETd51e57e3f4 {
    pub cmd: u32, // offset=0
    pub DATARMNETbb588401ec: u32, // offset=4
    pub ifindex: u32, // offset=8
    pub DATARMNET61b4abcc9b: i32, // offset=12
    pub saddr: [u32; 4], // offset=16
    pub daddr: [u32; 4], // offset=32
    pub sport: u16, // offset=48
    pub dport: u16, // offset=50
    pub DATARMNETe9aad463ce: u32, // offset=52
    pub tos: u8, // offset=56
    pub DATARMNETa400ad4f72: u8, // offset=57
    pub DATARMNET06d2413ad2: u8, // offset=58
    pub DATARMNET0711bbda6c: u8, // offset=59
    pub DATARMNETecca9147fd: [u8; 68], // offset=60
}
unsafe impl Sync for DATARMNETd51e57e3f4 {}
const _: [(); 128] = [(); core::mem::size_of::<DATARMNETd51e57e3f4>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETd51e57e3f4>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNETbb588401ec)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, ifindex)];
const _: [(); 12] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNET61b4abcc9b)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, saddr)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, daddr)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, sport)];
const _: [(); 50] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, dport)];
const _: [(); 52] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNETe9aad463ce)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, tos)];
const _: [(); 57] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNETa400ad4f72)];
const _: [(); 58] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNET06d2413ad2)];
const _: [(); 59] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNET0711bbda6c)];
const _: [(); 60] = [(); core::mem::offset_of!(DATARMNETd51e57e3f4, DATARMNETecca9147fd)];

// module-local | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETf21ed5deb4 {
    pub DATARMNET9d758b8e5b: u8, // offset=0
    pub DATARMNETe419bc836d: u8, // offset=1
    pub DATARMNETd43be7664c: u8, // offset=2
    pub DATARMNET06d2413ad2: u8, // offset=3
    pub saddr: [u32; 4], // offset=4
    pub daddr: [u32; 4], // offset=20
    pub sport: u16, // offset=36
    pub dport: u16, // offset=38
    pub DATARMNETe9aad463ce: u32, // offset=40
    pub tos: u8, // offset=44
    _pad_0: [u8; 3],
}
unsafe impl Sync for DATARMNETf21ed5deb4 {}
const _: [(); 48] = [(); core::mem::size_of::<DATARMNETf21ed5deb4>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETf21ed5deb4>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, DATARMNET9d758b8e5b)];
const _: [(); 1] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, DATARMNETe419bc836d)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, DATARMNETd43be7664c)];
const _: [(); 3] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, DATARMNET06d2413ad2)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, saddr)];
const _: [(); 20] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, daddr)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, sport)];
const _: [(); 38] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, dport)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, DATARMNETe9aad463ce)];
const _: [(); 44] = [(); core::mem::offset_of!(DATARMNETf21ed5deb4, tos)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_26c010a9f5a3 {
    pub saddr: u32,
    pub daddr: u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_26c010a9f5a3 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_26c010a9f5a3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_26c010a9f5a3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3c2b8ca29567 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3c2b8ca29567 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3c2b8ca29567>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3c2b8ca29567>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3c2b8ca67e3e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3c2b8ca67e3e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3c2b8ca67e3e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3c2b8ca67e3e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3c2b8ca70115 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3c2b8ca70115 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3c2b8ca70115>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3c2b8ca70115>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3c2b8caae9ec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3c2b8caae9ec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3c2b8caae9ec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3c2b8caae9ec>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_3f3ff70469ec {
    pub __val: *mut DATARMNETc4743b996e,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_3f3ff70469ec {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_3f3ff70469ec>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_3f3ff70469ec>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_493fd9290adb {
    pub __val: *mut DATARMNETb356c61ad6,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_493fd9290adb {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_493fd9290adb>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_493fd9290adb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5226a7a97663 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5226a7a97663 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5226a7a97663>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5226a7a97663>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_723fde775795 {
    pub __val: *mut DATARMNETc4743b996e,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_723fde775795 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_723fde775795>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_723fde775795>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_879287fbb2ec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_879287fbb2ec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_879287fbb2ec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_879287fbb2ec>()];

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

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_a37603041cae {
    pub saddr: in6_addr,
    pub daddr: in6_addr,
    pub _kforge_size_pad: [u8; 32],
}
unsafe impl Sync for __anon_rec_a37603041cae {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_a37603041cae>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_a37603041cae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c12b7d227175 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c12b7d227175 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c12b7d227175>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c12b7d227175>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c12b7d265a4c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c12b7d265a4c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c12b7d265a4c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c12b7d265a4c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c12b7d2a4323 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c12b7d2a4323 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c12b7d2a4323>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c12b7d2a4323>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_caa1bdb3535e {
    pub u6_addr8: [u8; 16],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_caa1bdb3535e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_caa1bdb3535e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_caa1bdb3535e>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_dd4ed5a69711 {
    pub __val: *mut DATARMNETb356c61ad6,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_dd4ed5a69711 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_dd4ed5a69711>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_dd4ed5a69711>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea2b826cd558 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea2b826cd558 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea2b826cd558>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea2b826cd558>()];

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
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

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
    pub snd_seq: u32, // offset=0
    pub snd_portid: u32, // offset=4
    _pad_0: [u8; 24],
    pub attrs: *mut *mut nlattr, // offset=32
    _pad_1: [u8; 64],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_info, snd_seq)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_info, snd_portid)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_ops {
    pub doit: Option<unsafe extern "C" fn(*mut sk_buff, *mut genl_info) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub dumpit: Option<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>, // offset=16
    _pad_1: [u8; 20],
    pub cmd: u8, // offset=44
    _pad_2: [u8; 1],
    pub flags: u8, // offset=46
    _pad_3: [u8; 1],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 16] = [(); core::mem::offset_of!(genl_ops, dumpit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];
const _: [(); 46] = [(); core::mem::offset_of!(genl_ops, flags)];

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

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iphdr {
    _pad_0: [u8; 1],
    pub tos: u8, // offset=1
    _pad_1: [u8; 4],
    pub frag_off: u16, // offset=6
    _pad_2: [u8; 1],
    pub protocol: u8, // offset=9
    _pad_3: [u8; 2],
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
}
const _: [(); 20] = [(); core::mem::size_of::<iphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<iphdr>()];
const _: [(); 1] = [(); core::mem::offset_of!(iphdr, tos)];
const _: [(); 6] = [(); core::mem::offset_of!(iphdr, frag_off)];
const _: [(); 9] = [(); core::mem::offset_of!(iphdr, protocol)];
const _: [(); 12] = [(); core::mem::offset_of!(iphdr, saddr)];
const _: [(); 16] = [(); core::mem::offset_of!(iphdr, daddr)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipv6hdr {
    _pad_0: [u8; 6],
    pub nexthdr: u8, // offset=6
    _pad_1: [u8; 1],
    pub saddr: in6_addr, // offset=8
    pub daddr: in6_addr, // offset=24
}
unsafe impl Sync for ipv6hdr {}
const _: [(); 40] = [(); core::mem::size_of::<ipv6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipv6hdr>()];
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
    _pad_0: [u8; 224],
    pub ifindex: i32, // offset=224
    _pad_1: [u8; 52],
    pub name: [u8; 16], // offset=280
    _pad_2: [u8; 2520],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_callback {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_callback {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_callback>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_callback>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmap_cmd_hdr {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
    pub cmd_name: u8, // offset=4
    _pad_1: [u8; 3],
    pub tx_id: u32, // offset=8
}
unsafe impl Sync for qmap_cmd_hdr {}
impl qmap_cmd_hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_cd_bit(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cd_bit(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_cmd_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cmd_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 12] = [(); core::mem::size_of::<qmap_cmd_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<qmap_cmd_hdr>()];
const _: [(); 1] = [(); core::mem::offset_of!(qmap_cmd_hdr, mux_id)];
const _: [(); 2] = [(); core::mem::offset_of!(qmap_cmd_hdr, pkt_len)];
const _: [(); 4] = [(); core::mem::offset_of!(qmap_cmd_hdr, cmd_name)];
const _: [(); 8] = [(); core::mem::offset_of!(qmap_cmd_hdr, tx_id)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rmnet_frag_descriptor {
    _pad_0: [u8; 88],
}
unsafe impl Sync for rmnet_frag_descriptor {}
const _: [(); 88] = [(); core::mem::size_of::<rmnet_frag_descriptor>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_frag_descriptor>()];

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

// kernel-abi | clang sizeof=504 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rmnet_priv {
    _pad_0: [u8; 488],
    pub aps_cb: [u8; 16], // offset=488
}
unsafe impl Sync for rmnet_priv {}
const _: [(); 504] = [(); core::mem::size_of::<rmnet_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv>()];
const _: [(); 488] = [(); core::mem::offset_of!(rmnet_priv, aps_cb)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 112],
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 112],
    pub len: u32, // offset=112
    _pad_1: [u8; 24],
    pub priority: u32, // offset=140
    _pad_2: [u8; 32],
    pub protocol: u16, // offset=176
    _pad_3: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_4: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skb_shared_hwtstamps {
    pub hwtstamp: i64, // offset=0
}
unsafe impl Sync for skb_shared_hwtstamps {}
const _: [(); 8] = [(); core::mem::size_of::<skb_shared_hwtstamps>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_hwtstamps>()];
const _: [(); 0] = [(); core::mem::offset_of!(skb_shared_hwtstamps, hwtstamp)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    pub entry: hlist_node, // offset=0
    pub expires: u64, // offset=16
    pub function: Option<unsafe extern "C" fn(*mut timer_list)>, // offset=24
    pub flags: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(timer_list, entry)];
const _: [(); 16] = [(); core::mem::offset_of!(timer_list, expires)];
const _: [(); 24] = [(); core::mem::offset_of!(timer_list, function)];
const _: [(); 32] = [(); core::mem::offset_of!(timer_list, flags)];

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

