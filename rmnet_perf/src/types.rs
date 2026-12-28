// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_perf_rmnet_perf_main_c_42_1_
pub const DATARMNET6030257476: u32 = 0 as u32;
pub const DATARMNET9420caeb53: u32 = 1 as u32;
pub const DATARMNET036a8433e0: u32 = 2 as u32;
pub const DATARMNET553ce0f746: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_perf_rmnet_perf_main_c_43_23_
pub const DATARMNETda6c092e19: u32 = 0 as u32;
pub const DATARMNET3b1665bc33: u32 = 1 as u32;
pub const DATARMNETf5c6d9329e: u32 = 2 as u32;
pub const DATARMNET951a42c086: u32 = 3 as u32;
pub const DATARMNET246991e0bf: u32 = 4 as u32;
pub const DATARMNET5b232a76af: u32 = 5 as u32;
pub const DATARMNETf1e02c5c94: u32 = 6 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_perf_rmnet_perf_main_c_45_23_
pub const DATARMNET055fcd05b3: u32 = 0 as u32;
pub const DATARMNETf1d566b8aa: u32 = 1 as u32;
pub const DATARMNET4b4a874099: u32 = 2 as u32;
pub const DATARMNETa5619df200: u32 = 3 as u32;
pub const DATARMNET906d0d1a72: u32 = 4 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_perf_rmnet_perf_tcp_c_31_1_
pub const DATARMNETe0e37fef7a: u32 = 0 as u32;
pub const DATARMNETf354672897: u32 = 1 as u32;
pub const DATARMNET9cc765a89e: u32 = 2 as u32;
pub const DATARMNETb03f9571a3: u32 = 3 as u32;
pub const DATARMNET53c8cfb28e: u32 = 4 as u32;
pub const DATARMNET74f0a28fec: u32 = 5 as u32;
pub const DATARMNETaa18c75b61: u32 = 6 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_datarmnet_ext_perf_rmnet_perf_udp_c_29_1_
pub const DATARMNETcffce1f6da: u32 = 0 as u32;
pub const DATARMNET1d79c7ae4b: u32 = 1 as u32;
pub const DATARMNETf1cd747d89: u32 = 2 as u32;
pub const DATARMNETf5e31b47ad: u32 = 3 as u32;
pub const DATARMNETbaf32ca0ac: u32 = 4 as u32;

// enum sock_flags
pub const SOCK_DEAD: u32 = 0 as u32;
pub const SOCK_DONE: u32 = 1 as u32;
pub const SOCK_URGINLINE: u32 = 2 as u32;
pub const SOCK_KEEPOPEN: u32 = 3 as u32;
pub const SOCK_LINGER: u32 = 4 as u32;
pub const SOCK_DESTROY: u32 = 5 as u32;
pub const SOCK_BROADCAST: u32 = 6 as u32;
pub const SOCK_TIMESTAMP: u32 = 7 as u32;
pub const SOCK_ZAPPED: u32 = 8 as u32;
pub const SOCK_USE_WRITE_QUEUE: u32 = 9 as u32;
pub const SOCK_DBG: u32 = 10 as u32;
pub const SOCK_RCVTSTAMP: u32 = 11 as u32;
pub const SOCK_RCVTSTAMPNS: u32 = 12 as u32;
pub const SOCK_LOCALROUTE: u32 = 13 as u32;
pub const SOCK_MEMALLOC: u32 = 14 as u32;
pub const SOCK_TIMESTAMPING_RX_SOFTWARE: u32 = 15 as u32;
pub const SOCK_FASYNC: u32 = 16 as u32;
pub const SOCK_RXQ_OVFL: u32 = 17 as u32;
pub const SOCK_ZEROCOPY: u32 = 18 as u32;
pub const SOCK_WIFI_STATUS: u32 = 19 as u32;
pub const SOCK_NOFCS: u32 = 20 as u32;
pub const SOCK_FILTER_LOCKED: u32 = 21 as u32;
pub const SOCK_SELECT_ERR_QUEUE: u32 = 22 as u32;
pub const SOCK_RCU_FREE: u32 = 23 as u32;
pub const SOCK_TXTIME: u32 = 24 as u32;
pub const SOCK_XDP: u32 = 25 as u32;
pub const SOCK_TSTAMP_NEW: u32 = 26 as u32;
pub const SOCK_RCVMARK: u32 = 27 as u32;
pub const SOCK_RCVPRIORITY: u32 = 28 as u32;
pub const SOCK_TIMESTAMPING_ANY: u32 = 29 as u32;

// module-local | clang sizeof=4100 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET0276dc600a {
    pub DATARMNETaab62d18d0: u16, // offset=0
    pub cmd_name: u8, // offset=2
    pub ack: u8, // offset=3
    pub DATARMNET7dcd62530f: [u8; 4096], // offset=4
}
unsafe impl Sync for DATARMNET0276dc600a {}
const _: [(); 4100] = [(); core::mem::size_of::<DATARMNET0276dc600a>()];
const _: [(); 2] = [(); core::mem::align_of::<DATARMNET0276dc600a>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET0276dc600a, DATARMNETaab62d18d0)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNET0276dc600a, cmd_name)];
const _: [(); 3] = [(); core::mem::offset_of!(DATARMNET0276dc600a, ack)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET0276dc600a, DATARMNET7dcd62530f)];

// module-local | clang sizeof=1128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET2af049cb88 {
    pub DATARMNETcd826f85c1: DATARMNETcbee5bfe39, // offset=0
    pub DATARMNETc5ec22d8f4: [DATARMNET980f4f86dc; 16], // offset=88
    pub DATARMNET11724e6fbe: u64, // offset=1112
    pub DATARMNET3e28742e7a: u64, // offset=1120
}
unsafe impl Sync for DATARMNET2af049cb88 {}
const _: [(); 1128] = [(); core::mem::size_of::<DATARMNET2af049cb88>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET2af049cb88>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET2af049cb88, DATARMNETcd826f85c1)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET2af049cb88, DATARMNETc5ec22d8f4)];
const _: [(); 1112] = [(); core::mem::offset_of!(DATARMNET2af049cb88, DATARMNET11724e6fbe)];
const _: [(); 1120] = [(); core::mem::offset_of!(DATARMNET2af049cb88, DATARMNET3e28742e7a)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET451f84b309 {
    pub DATARMNET190b4452e8: delayed_work, // offset=0
    pub DATARMNETcd94e0d3c7: bool, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for DATARMNET451f84b309 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNET451f84b309>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET451f84b309>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET451f84b309, DATARMNET190b4452e8)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET451f84b309, DATARMNETcd94e0d3c7)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET4b40fe9cd4 {
    pub DATARMNETdfe430c2d6: u32, // offset=0
    _pad_0: [u8; 12],
    pub DATARMNET2cb607d686: u32, // offset=16
    _pad_1: [u8; 12],
    pub DATARMNET08e913477e: u16, // offset=32
    pub DATARMNETda7f7fa492: u16, // offset=34
    pub DATARMNET0d956cc77a: u8, // offset=36
    _pad_2: [u8; 3],
}
unsafe impl Sync for DATARMNET4b40fe9cd4 {}
impl DATARMNET4b40fe9cd4 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET556bcfcf8f(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(32) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET556bcfcf8f(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET556bcfcf8f(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut u32, __val);
    }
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
const _: [(); 40] = [(); core::mem::size_of::<DATARMNET4b40fe9cd4>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET4b40fe9cd4>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET4b40fe9cd4, DATARMNETdfe430c2d6)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET4b40fe9cd4, DATARMNET2cb607d686)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET4b40fe9cd4, DATARMNET08e913477e)];
const _: [(); 34] = [(); core::mem::offset_of!(DATARMNET4b40fe9cd4, DATARMNETda7f7fa492)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNET4b40fe9cd4, DATARMNET0d956cc77a)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET67c61325df {
    pub DATARMNET0e6c4cf04c: DATARMNET980f4f86dc, // offset=0
}
unsafe impl Sync for DATARMNET67c61325df {}
const _: [(); 64] = [(); core::mem::size_of::<DATARMNET67c61325df>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET67c61325df>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET67c61325df, DATARMNET0e6c4cf04c)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET74cfea3d20 {
    pub DATARMNET190b4452e8: delayed_work, // offset=0
    pub DATARMNETcd94e0d3c7: bool, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for DATARMNET74cfea3d20 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNET74cfea3d20>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET74cfea3d20>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET74cfea3d20, DATARMNET190b4452e8)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET74cfea3d20, DATARMNETcd94e0d3c7)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET980f4f86dc {
    pub DATARMNET209094b7dd: u64, // offset=0
    pub DATARMNETfdd32eb79e: u64, // offset=8
    pub DATARMNET6c81844df0: u64, // offset=16
    pub DATARMNET462c6e2ad3: u64, // offset=24
    pub DATARMNET8409399739: u64, // offset=32
    pub DATARMNETcb286ca3be: u64, // offset=40
    pub DATARMNET2698e2274b: u64, // offset=48
    pub DATARMNET29b53445ac: u64, // offset=56
}
unsafe impl Sync for DATARMNET980f4f86dc {}
const _: [(); 64] = [(); core::mem::size_of::<DATARMNET980f4f86dc>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET980f4f86dc>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET209094b7dd)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNETfdd32eb79e)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET6c81844df0)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET462c6e2ad3)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET8409399739)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNETcb286ca3be)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET2698e2274b)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET980f4f86dc, DATARMNET29b53445ac)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa312f70a7c {
    pub cmd_name: u8, // offset=0
    _pad_0: [u8; 1],
    pub DATARMNETfdf7997f18: u16, // offset=2
}
unsafe impl Sync for DATARMNETa312f70a7c {}
const _: [(); 4] = [(); core::mem::size_of::<DATARMNETa312f70a7c>()];
const _: [(); 2] = [(); core::mem::align_of::<DATARMNETa312f70a7c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa312f70a7c, cmd_name)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNETa312f70a7c, DATARMNETfdf7997f18)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETac2887e8c4 {
    pub hash: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNET54338da2ff: DATARMNETee0c11924c, // offset=32
    pub DATARMNETa3e9a18f1b: *mut sock, // offset=72
    pub DATARMNET763f2e5fac: u64, // offset=80
    pub DATARMNET1717afebc7: u8, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for DATARMNETac2887e8c4 {}
const _: [(); 96] = [(); core::mem::size_of::<DATARMNETac2887e8c4>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETac2887e8c4>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, hash)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, DATARMNET54338da2ff)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, DATARMNETa3e9a18f1b)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, DATARMNET763f2e5fac)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNETac2887e8c4, DATARMNET1717afebc7)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETcbee5bfe39 {
    pub DATARMNET09a124a6d5: u64, // offset=0
    pub DATARMNET9447586660: u64, // offset=8
    pub DATARMNET3507da0e2a: u64, // offset=16
    pub DATARMNETa510b8513c: u64, // offset=24
    pub DATARMNET34fcb79334: u64, // offset=32
    pub DATARMNETda64236809: u64, // offset=40
    pub DATARMNETe6327165c4: u64, // offset=48
    pub DATARMNET9dbda9c770: u64, // offset=56
    pub DATARMNETaa87614a96: u64, // offset=64
    pub DATARMNET232a43aa2e: u64, // offset=72
    pub DATARMNET914ce4d7bc: u64, // offset=80
}
unsafe impl Sync for DATARMNETcbee5bfe39 {}
const _: [(); 88] = [(); core::mem::size_of::<DATARMNETcbee5bfe39>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETcbee5bfe39>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET09a124a6d5)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET9447586660)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET3507da0e2a)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNETa510b8513c)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET34fcb79334)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNETda64236809)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNETe6327165c4)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET9dbda9c770)];
const _: [(); 64] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNETaa87614a96)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET232a43aa2e)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETcbee5bfe39, DATARMNET914ce4d7bc)];

// module-local | clang sizeof=1192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETce5df1988e {
    pub DATARMNETbe4615133d: DATARMNET2af049cb88, // offset=0
    pub DATARMNET0b3510b126: DATARMNET67c61325df, // offset=1128
}
unsafe impl Sync for DATARMNETce5df1988e {}
const _: [(); 1192] = [(); core::mem::size_of::<DATARMNETce5df1988e>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETce5df1988e>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETce5df1988e, DATARMNETbe4615133d)];
const _: [(); 1128] = [(); core::mem::offset_of!(DATARMNETce5df1988e, DATARMNET0b3510b126)];

// module-local | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETddbc1e5435 {
    pub hash: hlist_node, // offset=0
    pub DATARMNET28bfe9e6ad: callback_head, // offset=16
    pub DATARMNET54338da2ff: DATARMNET4b40fe9cd4, // offset=32
    pub DATARMNET763f2e5fac: u64, // offset=72
    pub DATARMNETfef3675ce7: u32, // offset=80
    pub DATARMNET9076d335ab: u32, // offset=84
    pub DATARMNET9c389f3b86: u32, // offset=88
    pub DATARMNET9a57846b4e: u32, // offset=92
    pub DATARMNETb8fc35ed64: u32, // offset=96
    pub DATARMNET55056146f6: bool, // offset=100
    pub DATARMNET1717afebc7: u8, // offset=101
    _pad_0: [u8; 2],
}
unsafe impl Sync for DATARMNETddbc1e5435 {}
const _: [(); 104] = [(); core::mem::size_of::<DATARMNETddbc1e5435>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETddbc1e5435>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, hash)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET28bfe9e6ad)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET54338da2ff)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET763f2e5fac)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNETfef3675ce7)];
const _: [(); 84] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET9076d335ab)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET9c389f3b86)];
const _: [(); 92] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET9a57846b4e)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNETb8fc35ed64)];
const _: [(); 100] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET55056146f6)];
const _: [(); 101] = [(); core::mem::offset_of!(DATARMNETddbc1e5435, DATARMNET1717afebc7)];

// module-local | clang sizeof=16388 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETec7dafaa2f {
    pub DATARMNETaab62d18d0: u16, // offset=0
    pub cmd_name: u8, // offset=2
    pub ack: u8, // offset=3
    pub DATARMNET7dcd62530f: [u8; 16384], // offset=4
}
unsafe impl Sync for DATARMNETec7dafaa2f {}
const _: [(); 16388] = [(); core::mem::size_of::<DATARMNETec7dafaa2f>()];
const _: [(); 2] = [(); core::mem::align_of::<DATARMNETec7dafaa2f>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETec7dafaa2f, DATARMNETaab62d18d0)];
const _: [(); 2] = [(); core::mem::offset_of!(DATARMNETec7dafaa2f, cmd_name)];
const _: [(); 3] = [(); core::mem::offset_of!(DATARMNETec7dafaa2f, ack)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETec7dafaa2f, DATARMNET7dcd62530f)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETee0c11924c {
    pub DATARMNETdfe430c2d6: u32, // offset=0
    _pad_0: [u8; 12],
    pub DATARMNET2cb607d686: u32, // offset=16
    _pad_1: [u8; 12],
    pub DATARMNET08e913477e: u16, // offset=32
    pub DATARMNETda7f7fa492: u16, // offset=34
    pub DATARMNET0d956cc77a: u8, // offset=36
    _pad_2: [u8; 3],
}
unsafe impl Sync for DATARMNETee0c11924c {}
impl DATARMNETee0c11924c {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNET556bcfcf8f(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(32) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNET556bcfcf8f(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNET556bcfcf8f(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut u32, __val);
    }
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
const _: [(); 40] = [(); core::mem::size_of::<DATARMNETee0c11924c>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETee0c11924c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETee0c11924c, DATARMNETdfe430c2d6)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETee0c11924c, DATARMNET2cb607d686)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETee0c11924c, DATARMNET08e913477e)];
const _: [(); 34] = [(); core::mem::offset_of!(DATARMNETee0c11924c, DATARMNETda7f7fa492)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETee0c11924c, DATARMNET0d956cc77a)];

// module-local | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETf698794b6c {
    pub mux_id: u8, // offset=0
}
unsafe impl Sync for DATARMNETf698794b6c {}
const _: [(); 1] = [(); core::mem::size_of::<DATARMNETf698794b6c>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNETf698794b6c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETf698794b6c, mux_id)];

// module-local | clang sizeof=1200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETf723c861fa {
    pub DATARMNETfdf7997f18: u16, // offset=0
    _pad_0: [u8; 6],
    pub DATARMNETa57ae53d4c: DATARMNETce5df1988e, // offset=8
}
unsafe impl Sync for DATARMNETf723c861fa {}
const _: [(); 1200] = [(); core::mem::size_of::<DATARMNETf723c861fa>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETf723c861fa>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETf723c861fa, DATARMNETfdf7997f18)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETf723c861fa, DATARMNETa57ae53d4c)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_01c950abf3dd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_01c950abf3dd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_01c950abf3dd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_01c950abf3dd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_01c950afdcb4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_01c950afdcb4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_01c950afdcb4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_01c950afdcb4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_01c950b44862 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_01c950b44862 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_01c950b44862>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_01c950b44862>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_01c950c002e7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_01c950c002e7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_01c950c002e7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_01c950c002e7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_01c950c085be {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_01c950c085be {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_01c950c085be>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_01c950c085be>()];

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

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2838cc2fb18d {
    pub DATARMNET556bcfcf8f: u32,
    pub DATARMNET08e913477e: u16,
    pub DATARMNETda7f7fa492: u16,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_2838cc2fb18d {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_2838cc2fb18d>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2838cc2fb18d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5a241b9453f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5a241b9453f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5a241b9453f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5a241b9453f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5a241ba4fcfa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5a241ba4fcfa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5a241ba4fcfa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5a241ba4fcfa>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fe672407098 {
    pub pending: u8, // offset=0
    _pad_0: [u8; 15],
}
unsafe impl Sync for __anon_rec_5fe672407098 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_5fe672407098>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_5fe672407098>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_5fe672407098, pending)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cc95f06ac25 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cc95f06ac25 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cc95f06ac25>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cc95f06ac25>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cc95f0f00aa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cc95f0f00aa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cc95f0f00aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cc95f0f00aa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cc95f17552f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cc95f17552f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cc95f17552f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cc95f17552f>()];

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

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b101315f87f8 {
    pub DATARMNET556bcfcf8f: u32,
    pub DATARMNET08e913477e: u16,
    pub DATARMNETda7f7fa492: u16,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_b101315f87f8 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_b101315f87f8>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_b101315f87f8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b572ba7728cc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b572ba7728cc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b572ba7728cc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b572ba7728cc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b5f9f20a672d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b5f9f20a672d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b5f9f20a672d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b5f9f20a672d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b5f9f20e5004 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b5f9f20e5004 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b5f9f20e5004>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b5f9f20e5004>()];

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
    pub hash: u32,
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
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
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
    _pad_1: [u8; 2],
    pub n_mcgrps: u8, // offset=32
    _pad_2: [u8; 7],
    pub policy: *const nla_policy, // offset=40
    _pad_3: [u8; 32],
    pub ops: *const genl_ops, // offset=80
    _pad_4: [u8; 16],
    pub mcgrps: *const genl_multicast_group, // offset=104
    _pad_5: [u8; 48],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 24] = [(); core::mem::offset_of!(genl_family, maxattr)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_family, n_mcgrps)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_family, policy)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(genl_family, mcgrps)];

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
    _pad_1: [u8; 3],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];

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
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct in6_addr {
    _pad_0: [u8; 16],
}
unsafe impl Sync for in6_addr {}
const _: [(); 16] = [(); core::mem::size_of::<in6_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<in6_addr>()];

// kernel-abi | clang sizeof=1432 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inet_connection_sock {
    _pad_0: [u8; 1288],
    pub icsk_ack: __anon_rec_5fe672407098, // offset=1288
    _pad_1: [u8; 128],
}
unsafe impl Sync for inet_connection_sock {}
const _: [(); 1432] = [(); core::mem::size_of::<inet_connection_sock>()];
const _: [(); 8] = [(); core::mem::align_of::<inet_connection_sock>()];
const _: [(); 1288] = [(); core::mem::offset_of!(inet_connection_sock, icsk_ack)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iphdr {
    _pad_0: [u8; 9],
    pub protocol: u8, // offset=9
    _pad_1: [u8; 2],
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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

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
    _pad_1: [u8; 2588],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 224] = [(); core::mem::offset_of!(net_device, ifindex)];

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

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct qmap_cmd_hdr {
    _pad_0: [u8; 1],
    pub mux_id: u8, // offset=1
    pub pkt_len: u16, // offset=2
    pub cmd_name: u8, // offset=4
    _pad_1: [u8; 7],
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
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct refcount_struct {
    _pad_0: [u8; 4],
}
unsafe impl Sync for refcount_struct {}
const _: [(); 4] = [(); core::mem::size_of::<refcount_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<refcount_struct>()];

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

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_skb_cb {
    _pad_0: [u8; 2],
    pub tethered: bool, // offset=2
    _pad_1: [u8; 9],
    pub bif: u32, // offset=12
    pub ack_thresh: u32, // offset=16
    pub ack_forced: u32, // offset=20
}
unsafe impl Sync for rmnet_skb_cb {}
const _: [(); 24] = [(); core::mem::size_of::<rmnet_skb_cb>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_skb_cb>()];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_skb_cb, tethered)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_skb_cb, bif)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_skb_cb, ack_thresh)];
const _: [(); 20] = [(); core::mem::offset_of!(rmnet_skb_cb, ack_forced)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 16],
    pub dev: *mut net_device, // offset=16
    pub sk: *mut sock, // offset=24
    _pad_1: [u8; 8],
    pub cb: [u8; 48], // offset=40
    _pad_2: [u8; 24],
    pub len: u32, // offset=112
    _pad_3: [u8; 24],
    pub priority: u32, // offset=140
    _pad_4: [u8; 4],
    pub hash: u32, // offset=148
    _pad_5: [u8; 24],
    pub protocol: u16, // offset=176
    _pad_6: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_7: [u8; 16],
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
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(130);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(130);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 16] = [(); core::mem::offset_of!(sk_buff, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(sk_buff, sk)];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];
const _: [(); 148] = [(); core::mem::offset_of!(sk_buff, hash)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slock_owned {
    _pad_0: [u8; 4],
    pub slock: spinlock, // offset=4
}
unsafe impl Sync for slock_owned {}
const _: [(); 8] = [(); core::mem::size_of::<slock_owned>()];
const _: [(); 4] = [(); core::mem::align_of::<slock_owned>()];
const _: [(); 4] = [(); core::mem::offset_of!(slock_owned, slock)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sock {
    pub __sk_common: sock_common, // offset=0
    _pad_0: [u8; 184],
    pub sk_lock: socket_lock_t, // offset=320
    _pad_1: [u8; 231],
    pub sk_shutdown: u8, // offset=583
    _pad_2: [u8; 216],
}
unsafe impl Sync for sock {}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];
const _: [(); 0] = [(); core::mem::offset_of!(sock, __sk_common)];
const _: [(); 320] = [(); core::mem::offset_of!(sock, sk_lock)];
const _: [(); 583] = [(); core::mem::offset_of!(sock, sk_shutdown)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock_common {
    _pad_0: [u8; 18],
    pub skc_state: u8, // offset=18
    _pad_1: [u8; 109],
    pub skc_refcnt: refcount_struct, // offset=128
    _pad_2: [u8; 4],
}
unsafe impl Sync for sock_common {}
const _: [(); 136] = [(); core::mem::size_of::<sock_common>()];
const _: [(); 8] = [(); core::mem::align_of::<sock_common>()];
const _: [(); 18] = [(); core::mem::offset_of!(sock_common, skc_state)];
const _: [(); 128] = [(); core::mem::offset_of!(sock_common, skc_refcnt)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct socket_lock_t {
    _pad_0: [u8; 4],
    pub slock: spinlock, // offset=4
    _pad_1: [u8; 24],
}
unsafe impl Sync for socket_lock_t {}
const _: [(); 32] = [(); core::mem::size_of::<socket_lock_t>()];
const _: [(); 8] = [(); core::mem::align_of::<socket_lock_t>()];
const _: [(); 4] = [(); core::mem::offset_of!(socket_lock_t, slock)];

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
pub struct tcphdr {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    pub seq: u32, // offset=4
    pub ack_seq: u32, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for tcphdr {}
impl tcphdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_ack(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ack(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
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
    #[inline(always)]
    pub const unsafe fn __bf_get_syn(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_syn(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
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
}
const _: [(); 20] = [(); core::mem::size_of::<tcphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(tcphdr, dest)];
const _: [(); 4] = [(); core::mem::offset_of!(tcphdr, seq)];
const _: [(); 8] = [(); core::mem::offset_of!(tcphdr, ack_seq)];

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
    pub len: u16, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for udphdr {}
const _: [(); 8] = [(); core::mem::size_of::<udphdr>()];
const _: [(); 2] = [(); core::mem::align_of::<udphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(udphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(udphdr, dest)];
const _: [(); 4] = [(); core::mem::offset_of!(udphdr, len)];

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

