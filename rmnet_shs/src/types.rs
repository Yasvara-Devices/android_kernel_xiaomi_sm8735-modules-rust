// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum freq_qos_req_type
pub const FREQ_QOS_MIN: u32 = 1 as u32;
pub const FREQ_QOS_MAX: u32 = 2 as u32;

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

// enum rx_handler_result
pub const RX_HANDLER_CONSUMED: u32 = 0 as u32;
pub const RX_HANDLER_ANOTHER: u32 = 1 as u32;
pub const RX_HANDLER_EXACT: u32 = 2 as u32;
pub const RX_HANDLER_PASS: u32 = 3 as u32;

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET0331d6732d {
    pub DATARMNET32e10c59ce: list_head, // offset=0
    pub list: hlist_node, // offset=16
    pub DATARMNET54338da2ff: DATARMNETbf4d34b241, // offset=32
}
unsafe impl Sync for DATARMNET0331d6732d {}
const _: [(); 80] = [(); core::mem::size_of::<DATARMNET0331d6732d>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET0331d6732d>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET0331d6732d, DATARMNET32e10c59ce)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET0331d6732d, list)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET0331d6732d, DATARMNET54338da2ff)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET09a412b1c6 {
    pub DATARMNETd502c0412a: list_head, // offset=0
    pub DATARMNET324c1a8f98: u64, // offset=16
    pub DATARMNET253a9fc708: u64, // offset=24
    pub hash: u32, // offset=32
    pub DATARMNET42a992465f: u16, // offset=36
    _pad_0: [u8; 2],
}
unsafe impl Sync for DATARMNET09a412b1c6 {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNET09a412b1c6>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET09a412b1c6>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET09a412b1c6, DATARMNETd502c0412a)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET09a412b1c6, DATARMNET324c1a8f98)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET09a412b1c6, DATARMNET253a9fc708)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET09a412b1c6, hash)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNET09a412b1c6, DATARMNET42a992465f)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET13c47d154e {
    pub DATARMNETec0e3cb8f0: list_head, // offset=0
    pub ip_hdr: __anon_rec_ef3011244141, // offset=16
    pub DATARMNETe33b41dad9: __anon_rec_44e45cc0775f, // offset=56
    _pad_0: [u8; 4],
    pub DATARMNET324c1a8f98: u64, // offset=80
    pub DATARMNET253a9fc708: u64, // offset=88
    pub DATARMNETbb80fccd97: u64, // offset=96
    pub DATARMNET95266642d1: u64, // offset=104
    pub DATARMNET0d682bcb29: u64, // offset=112
    pub DATARMNET20e8fc9db8: u64, // offset=120
    pub hash: u32, // offset=128
    pub DATARMNET42a992465f: u16, // offset=132
    pub trans_proto: u16, // offset=134
    pub mux_id: u8, // offset=136
    _pad_1: [u8; 7],
}
unsafe impl Sync for DATARMNET13c47d154e {}
const _: [(); 144] = [(); core::mem::size_of::<DATARMNET13c47d154e>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET13c47d154e>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNETec0e3cb8f0)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET13c47d154e, ip_hdr)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNETe33b41dad9)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET324c1a8f98)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET253a9fc708)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNETbb80fccd97)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET95266642d1)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET0d682bcb29)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET20e8fc9db8)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNET13c47d154e, hash)];
const _: [(); 132] = [(); core::mem::offset_of!(DATARMNET13c47d154e, DATARMNET42a992465f)];
const _: [(); 134] = [(); core::mem::offset_of!(DATARMNET13c47d154e, trans_proto)];
const _: [(); 136] = [(); core::mem::offset_of!(DATARMNET13c47d154e, mux_id)];

// module-local | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET1564093dbc {
    pub seq: u8, // offset=0
}
unsafe impl Sync for DATARMNET1564093dbc {}
const _: [(); 1] = [(); core::mem::size_of::<DATARMNET1564093dbc>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET1564093dbc>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET1564093dbc, seq)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET177911299b {
    pub list: [DATARMNET4a3b3209dd; 1], // offset=0
    _pad_0: [u8; 4],
    pub timestamp: u64, // offset=104
    pub list_len: u16, // offset=112
    pub valid: u8, // offset=114
    _pad_1: [u8; 5],
}
unsafe impl Sync for DATARMNET177911299b {}
const _: [(); 120] = [(); core::mem::size_of::<DATARMNET177911299b>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET177911299b>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET177911299b, list)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET177911299b, timestamp)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET177911299b, list_len)];
const _: [(); 114] = [(); core::mem::offset_of!(DATARMNET177911299b, valid)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET1ac24ff95c {
    pub DATARMNET8c11bd9466: u32, // offset=0
    pub ack_thresh: u32, // offset=4
}
unsafe impl Sync for DATARMNET1ac24ff95c {}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNET1ac24ff95c>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET1ac24ff95c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET1ac24ff95c, DATARMNET8c11bd9466)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET1ac24ff95c, ack_thresh)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET228056d4b7 {
    pub DATARMNETab5c1e9ad5: list_head, // offset=0
    pub DATARMNET68714ac92c: i64, // offset=16
    pub DATARMNET9853a006ae: u64, // offset=24
    pub DATARMNETde6a309f37: u64, // offset=32
    pub DATARMNETc589c49a2e: u64, // offset=40
    pub DATARMNET7fc41d655d: u64, // offset=48
    pub rx_bytes: u64, // offset=56
    pub DATARMNET57f040bb2c: u64, // offset=64
    pub DATARMNET324c1a8f98: u64, // offset=72
    pub DATARMNETbb80fccd97: u64, // offset=80
    pub DATARMNET27c3925eff: u64, // offset=88
    pub DATARMNET8233cb4988: u64, // offset=96
    pub DATARMNET253a9fc708: u64, // offset=104
    pub DATARMNETc0b20e240a: u64, // offset=112
    pub DATARMNETae196235f2: u32, // offset=120
    pub DATARMNET8b9956a3f9: u32, // offset=124
    pub DATARMNET69770f8ef7: u32, // offset=128
    pub DATARMNET14b0d18481: u32, // offset=132
    pub DATARMNET17380ba0f8: u32, // offset=136
    pub flows: i32, // offset=140
    pub DATARMNET42a992465f: u16, // offset=144
    _pad_0: [u8; 6],
}
unsafe impl Sync for DATARMNET228056d4b7 {}
const _: [(); 152] = [(); core::mem::size_of::<DATARMNET228056d4b7>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET228056d4b7>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETab5c1e9ad5)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET68714ac92c)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET9853a006ae)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETde6a309f37)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETc589c49a2e)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET7fc41d655d)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET228056d4b7, rx_bytes)];
const _: [(); 64] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET57f040bb2c)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET324c1a8f98)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETbb80fccd97)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET27c3925eff)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET8233cb4988)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET253a9fc708)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETc0b20e240a)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNETae196235f2)];
const _: [(); 124] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET8b9956a3f9)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET69770f8ef7)];
const _: [(); 132] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET14b0d18481)];
const _: [(); 136] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET17380ba0f8)];
const _: [(); 140] = [(); core::mem::offset_of!(DATARMNET228056d4b7, flows)];
const _: [(); 144] = [(); core::mem::offset_of!(DATARMNET228056d4b7, DATARMNET42a992465f)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET257fd3bf84 {
    pub DATARMNETde47bee4ac: *mut cpu_freq, // offset=0
}
unsafe impl Sync for DATARMNET257fd3bf84 {}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNET257fd3bf84>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET257fd3bf84>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET257fd3bf84, DATARMNETde47bee4ac)];

// module-local | clang sizeof=118 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNET26737fb11e {
    pub ip_hdr: __anon_rec_9f771425ae4a, // offset=0
    _pad_0: [u8; 20],
    pub DATARMNET324c1a8f98: u64, // offset=60
    pub DATARMNET253a9fc708: u64, // offset=68
    pub DATARMNETbb80fccd97: u64, // offset=76
    pub DATARMNET95266642d1: u64, // offset=84
    pub DATARMNET0d682bcb29: u64, // offset=92
    pub DATARMNET20e8fc9db8: u64, // offset=100
    pub hash: u32, // offset=108
    pub DATARMNET42a992465f: u16, // offset=112
    pub trans_proto: u16, // offset=114
    pub mux_id: u8, // offset=116
    pub DATARMNETda8e8ae7ed: u8, // offset=117
}
unsafe impl Sync for DATARMNET26737fb11e {}
impl DATARMNET26737fb11e {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETe33b41dad9(this: *mut Self) -> *mut __anon_rec_108c52a4a254 {
        (this as *mut u8).add(40) as *mut __anon_rec_108c52a4a254
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETe33b41dad9(this: *const Self) -> __anon_rec_108c52a4a254 {
        core::ptr::read_unaligned((this as *const u8).add(40) as *const __anon_rec_108c52a4a254)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETe33b41dad9(this: *mut Self, __val: __anon_rec_108c52a4a254) {
        core::ptr::write_unaligned((this as *mut u8).add(40) as *mut __anon_rec_108c52a4a254, __val);
    }
}
const _: [(); 118] = [(); core::mem::size_of::<DATARMNET26737fb11e>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET26737fb11e>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET26737fb11e, ip_hdr)];
const _: [(); 60] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET324c1a8f98)];
const _: [(); 68] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET253a9fc708)];
const _: [(); 76] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNETbb80fccd97)];
const _: [(); 84] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET95266642d1)];
const _: [(); 92] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET0d682bcb29)];
const _: [(); 100] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET20e8fc9db8)];
const _: [(); 108] = [(); core::mem::offset_of!(DATARMNET26737fb11e, hash)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNET42a992465f)];
const _: [(); 114] = [(); core::mem::offset_of!(DATARMNET26737fb11e, trans_proto)];
const _: [(); 116] = [(); core::mem::offset_of!(DATARMNET26737fb11e, mux_id)];
const _: [(); 117] = [(); core::mem::offset_of!(DATARMNET26737fb11e, DATARMNETda8e8ae7ed)];

// module-local | clang sizeof=27 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNET33582f7450 {
    pub DATARMNET18b7a5b761: u64, // offset=0
    pub DATARMNET4da6031170: u64, // offset=8
    pub DATARMNET4df302dbd6: u64, // offset=16
    pub DATARMNET42a992465f: u16, // offset=24
    pub DATARMNETf510b48c29: u8, // offset=26
}
unsafe impl Sync for DATARMNET33582f7450 {}
const _: [(); 27] = [(); core::mem::size_of::<DATARMNET33582f7450>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET33582f7450>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET33582f7450, DATARMNET18b7a5b761)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET33582f7450, DATARMNET4da6031170)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET33582f7450, DATARMNET4df302dbd6)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET33582f7450, DATARMNET42a992465f)];
const _: [(); 26] = [(); core::mem::offset_of!(DATARMNET33582f7450, DATARMNETf510b48c29)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET37ef896af8 {
    pub DATARMNET33110a3ff5: work_struct, // offset=0
    pub port: *mut rmnet_port, // offset=32
}
unsafe impl Sync for DATARMNET37ef896af8 {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNET37ef896af8>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET37ef896af8>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET37ef896af8, DATARMNET33110a3ff5)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET37ef896af8, port)];

// module-local | clang sizeof=38 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNET3a84fbfeae {
    pub DATARMNET324c1a8f98: u64, // offset=0
    pub DATARMNET253a9fc708: u64, // offset=8
    pub DATARMNETbb80fccd97: u64, // offset=16
    pub hash: u32, // offset=24
    pub bif: u32, // offset=28
    pub ack_thresh: u32, // offset=32
    pub DATARMNET42a992465f: u16, // offset=36
}
unsafe impl Sync for DATARMNET3a84fbfeae {}
const _: [(); 38] = [(); core::mem::size_of::<DATARMNET3a84fbfeae>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET3a84fbfeae>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, DATARMNET324c1a8f98)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, DATARMNET253a9fc708)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, DATARMNETbb80fccd97)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, hash)];
const _: [(); 28] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, bif)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, ack_thresh)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNET3a84fbfeae, DATARMNET42a992465f)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET47a6995138 {
    pub DATARMNET02523bfb57: list_head, // offset=0
    pub DATARMNET18b7a5b761: u64, // offset=16
    pub DATARMNET4da6031170: u64, // offset=24
    pub DATARMNET4df302dbd6: u64, // offset=32
    pub DATARMNET42a992465f: u16, // offset=40
    _pad_0: [u8; 6],
}
unsafe impl Sync for DATARMNET47a6995138 {}
const _: [(); 48] = [(); core::mem::size_of::<DATARMNET47a6995138>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET47a6995138>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET47a6995138, DATARMNET02523bfb57)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET47a6995138, DATARMNET18b7a5b761)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET47a6995138, DATARMNET4da6031170)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET47a6995138, DATARMNET4df302dbd6)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET47a6995138, DATARMNET42a992465f)];

// module-local | clang sizeof=100 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET4a3b3209dd {
    pub DATARMNETdf2dbc641f: [u8; 98], // offset=0
    pub msg_type: u16, // offset=98
}
unsafe impl Sync for DATARMNET4a3b3209dd {}
const _: [(); 100] = [(); core::mem::size_of::<DATARMNET4a3b3209dd>()];
const _: [(); 2] = [(); core::mem::align_of::<DATARMNET4a3b3209dd>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET4a3b3209dd, DATARMNETdf2dbc641f)];
const _: [(); 98] = [(); core::mem::offset_of!(DATARMNET4a3b3209dd, msg_type)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET4e6b0cd2b8 {
    pub DATARMNET9dd9bc4abb: *mut cpu_freq, // offset=0
}
unsafe impl Sync for DATARMNET4e6b0cd2b8 {}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNET4e6b0cd2b8>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET4e6b0cd2b8>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET4e6b0cd2b8, DATARMNET9dd9bc4abb)];

// module-local | clang sizeof=76 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET506d6d2edb {
    pub DATARMNET85a9848b29: u32, // offset=0
    pub DATARMNET637025ccc1: u8, // offset=4
    _pad_0: [u8; 3],
    pub DATARMNETef524c3133: [u32; 8], // offset=8
    pub DATARMNET6beee7b91c: [u32; 8], // offset=40
    pub DATARMNETe306607c08: u32, // offset=72
}
unsafe impl Sync for DATARMNET506d6d2edb {}
const _: [(); 76] = [(); core::mem::size_of::<DATARMNET506d6d2edb>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET506d6d2edb>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET506d6d2edb, DATARMNET85a9848b29)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET506d6d2edb, DATARMNET637025ccc1)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET506d6d2edb, DATARMNETef524c3133)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET506d6d2edb, DATARMNET6beee7b91c)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET506d6d2edb, DATARMNETe306607c08)];

// module-local | clang sizeof=97 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNET57ccbe14f3 {
    pub name: [u8; 16], // offset=0
    pub DATARMNET77de6e34f2: u64, // offset=16
    pub hw_evict: u64, // offset=24
    pub DATARMNET870c3dafcb: u64, // offset=32
    pub coal_tcp: u64, // offset=40
    pub coal_tcp_bytes: u64, // offset=48
    pub coal_udp: u64, // offset=56
    pub coal_udp_bytes: u64, // offset=64
    pub DATARMNET257fc4b2d4: u64, // offset=72
    pub DATARMNET4eb77c78e6: u64, // offset=80
    pub pb_marker_seq: u64, // offset=88
    pub mux_id: u8, // offset=96
}
unsafe impl Sync for DATARMNET57ccbe14f3 {}
const _: [(); 97] = [(); core::mem::size_of::<DATARMNET57ccbe14f3>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET57ccbe14f3>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, name)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, DATARMNET77de6e34f2)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, hw_evict)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, DATARMNET870c3dafcb)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, coal_tcp)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, coal_tcp_bytes)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, coal_udp)];
const _: [(); 64] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, coal_udp_bytes)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, DATARMNET257fc4b2d4)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, DATARMNET4eb77c78e6)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, pb_marker_seq)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET57ccbe14f3, mux_id)];

// module-local | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET63d7680df2 {
    pub ip_hdr: __anon_rec_e2dea64e9a14, // offset=0
    pub DATARMNETe33b41dad9: __anon_rec_ce8dfded6030, // offset=40
    _pad_0: [u8; 4],
    pub DATARMNET04c88b8191: list_head, // offset=64
    pub dev: *mut net_device, // offset=80
    pub DATARMNET341ea38662: *mut DATARMNET6c78e47d24, // offset=88
    pub DATARMNETae4b27456e: DATARMNETa034b2e60c, // offset=96
    pub list: hlist_node, // offset=128
    pub DATARMNET11930c5df8: u64, // offset=144
    pub DATARMNETa8940e4a7b: u64, // offset=152
    pub DATARMNET2594c418db: u64, // offset=160
    pub DATARMNET3ecedac168: u64, // offset=168
    pub DATARMNETce5f56eab9: u64, // offset=176
    pub DATARMNET1743c92e66: u32, // offset=184
    pub queue_head: u32, // offset=188
    pub hash: u32, // offset=192
    pub bif: u32, // offset=196
    pub ack_thresh: u32, // offset=200
    pub map_index: u16, // offset=204
    pub map_cpu: u16, // offset=206
    pub DATARMNETfbbec4c537: u16, // offset=208
    pub DATARMNETa59ce1fd2d: u16, // offset=210
    pub DATARMNET85c698ec34: u8, // offset=212
    _pad_1: [u8; 1],
    pub DATARMNET0371465875: u16, // offset=214
    pub DATARMNET1e9d25d9ff: u16, // offset=216
    pub DATARMNET6250e93187: u8, // offset=218
    pub DATARMNET80eb31d7b8: u8, // offset=219
    pub DATARMNETd986107d55: u8, // offset=220
    pub mux_id: u8, // offset=221
    _pad_2: [u8; 2],
}
unsafe impl Sync for DATARMNET63d7680df2 {}
const _: [(); 224] = [(); core::mem::size_of::<DATARMNET63d7680df2>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET63d7680df2>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET63d7680df2, ip_hdr)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETe33b41dad9)];
const _: [(); 64] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET04c88b8191)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET63d7680df2, dev)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET341ea38662)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETae4b27456e)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNET63d7680df2, list)];
const _: [(); 144] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET11930c5df8)];
const _: [(); 152] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETa8940e4a7b)];
const _: [(); 160] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET2594c418db)];
const _: [(); 168] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET3ecedac168)];
const _: [(); 176] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETce5f56eab9)];
const _: [(); 184] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET1743c92e66)];
const _: [(); 188] = [(); core::mem::offset_of!(DATARMNET63d7680df2, queue_head)];
const _: [(); 192] = [(); core::mem::offset_of!(DATARMNET63d7680df2, hash)];
const _: [(); 196] = [(); core::mem::offset_of!(DATARMNET63d7680df2, bif)];
const _: [(); 200] = [(); core::mem::offset_of!(DATARMNET63d7680df2, ack_thresh)];
const _: [(); 204] = [(); core::mem::offset_of!(DATARMNET63d7680df2, map_index)];
const _: [(); 206] = [(); core::mem::offset_of!(DATARMNET63d7680df2, map_cpu)];
const _: [(); 208] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETfbbec4c537)];
const _: [(); 210] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETa59ce1fd2d)];
const _: [(); 212] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET85c698ec34)];
const _: [(); 214] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET0371465875)];
const _: [(); 216] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET1e9d25d9ff)];
const _: [(); 218] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET6250e93187)];
const _: [(); 219] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNET80eb31d7b8)];
const _: [(); 220] = [(); core::mem::offset_of!(DATARMNET63d7680df2, DATARMNETd986107d55)];
const _: [(); 221] = [(); core::mem::offset_of!(DATARMNET63d7680df2, mux_id)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNET661e7a8566 {
    pub DATARMNET68a58889b0: [i32; 3], // offset=0
    pub DATARMNET1c7c913c7b: [i32; 3], // offset=12
}
unsafe impl Sync for DATARMNET661e7a8566 {}
const _: [(); 24] = [(); core::mem::size_of::<DATARMNET661e7a8566>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET661e7a8566>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET661e7a8566, DATARMNET68a58889b0)];
const _: [(); 12] = [(); core::mem::offset_of!(DATARMNET661e7a8566, DATARMNET1c7c913c7b)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET6c41b886b2 {
    pub DATARMNET4da4612f1e: u32, // offset=0
    pub DATARMNETa3f89581b5: u32, // offset=4
    pub DATARMNETc790ff30fc: u16, // offset=8
    pub DATARMNET208ea67e1d: u16, // offset=10
}
unsafe impl Sync for DATARMNET6c41b886b2 {}
const _: [(); 12] = [(); core::mem::size_of::<DATARMNET6c41b886b2>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET6c41b886b2>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET6c41b886b2, DATARMNET4da4612f1e)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET6c41b886b2, DATARMNETa3f89581b5)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET6c41b886b2, DATARMNETc790ff30fc)];
const _: [(); 10] = [(); core::mem::offset_of!(DATARMNET6c41b886b2, DATARMNET208ea67e1d)];

// module-local | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET6c78e47d24 {
    pub DATARMNET61e1ee0e95: [u64; 8], // offset=0
    pub DATARMNET742867e97a: list_head, // offset=64
    pub DATARMNET6de26f0feb: list_head, // offset=80
    pub DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, // offset=96
    pub DATARMNETadd51beef4: i64, // offset=104
    pub DATARMNET68714ac92c: i64, // offset=112
    pub DATARMNET42ceaf5cc2: i64, // offset=120
    pub DATARMNET4b4a76b094: u64, // offset=128
    pub rx_bytes: u64, // offset=136
    pub DATARMNETa7352711af: u64, // offset=144
    pub DATARMNET324c1a8f98: u64, // offset=152
    pub DATARMNETbb80fccd97: u64, // offset=160
    pub DATARMNET6c2816c16a: u64, // offset=168
    pub DATARMNET253a9fc708: u64, // offset=176
    pub DATARMNET95266642d1: u64, // offset=184
    pub DATARMNET0d682bcb29: u64, // offset=192
    pub DATARMNET20e8fc9db8: u64, // offset=200
    pub DATARMNETd34f4b12cd: u64, // offset=208
    pub DATARMNET96e0dea53e: u64, // offset=216
    pub DATARMNET3ecedac168: u64, // offset=224
    pub DATARMNETce5f56eab9: u64, // offset=232
    pub DATARMNET6edbc8b649: u64, // offset=240
    pub DATARMNET4025a4ec90: u64, // offset=248
    pub DATARMNETde6a309f37: u64, // offset=256
    pub DATARMNET3b7421773f: u32, // offset=264
    pub DATARMNET77b978dd84: u32, // offset=268
    pub DATARMNET9fb369ce5f: u32, // offset=272
    pub DATARMNET17f2abdf03: u32, // offset=276
    pub DATARMNET399c840115: u32, // offset=280
    pub DATARMNET1a1d89d417: u32, // offset=284
    pub DATARMNETb932033f50: u32, // offset=288
    pub hash: u32, // offset=292
    pub bif: u32, // offset=296
    pub ack_thresh: u32, // offset=300
    pub DATARMNETb5f5519502: i32, // offset=304
    pub DATARMNET6e1a4eaf09: u16, // offset=308
    pub DATARMNET7c894c2f8f: u16, // offset=310
    pub DATARMNET1e9d25d9ff: u16, // offset=312
    pub DATARMNET29c6349349: u8, // offset=314
    pub mux_id: u8, // offset=315
    pub DATARMNET0dc393a345: u8, // offset=316
    pub DATARMNET0bfc2b2c85: u8, // offset=317
    pub DATARMNET8a4e1d5aaa: u8, // offset=318
    pub DATARMNET87636d0152: u8, // offset=319
}
unsafe impl Sync for DATARMNET6c78e47d24 {}
const _: [(); 320] = [(); core::mem::size_of::<DATARMNET6c78e47d24>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET6c78e47d24>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET61e1ee0e95)];
const _: [(); 64] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET742867e97a)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET6de26f0feb)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET63b1a086d5)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETadd51beef4)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET68714ac92c)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET42ceaf5cc2)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET4b4a76b094)];
const _: [(); 136] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, rx_bytes)];
const _: [(); 144] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETa7352711af)];
const _: [(); 152] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET324c1a8f98)];
const _: [(); 160] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETbb80fccd97)];
const _: [(); 168] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET6c2816c16a)];
const _: [(); 176] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET253a9fc708)];
const _: [(); 184] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET95266642d1)];
const _: [(); 192] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET0d682bcb29)];
const _: [(); 200] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET20e8fc9db8)];
const _: [(); 208] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETd34f4b12cd)];
const _: [(); 216] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET96e0dea53e)];
const _: [(); 224] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET3ecedac168)];
const _: [(); 232] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETce5f56eab9)];
const _: [(); 240] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET6edbc8b649)];
const _: [(); 248] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET4025a4ec90)];
const _: [(); 256] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETde6a309f37)];
const _: [(); 264] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET3b7421773f)];
const _: [(); 268] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET77b978dd84)];
const _: [(); 272] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET9fb369ce5f)];
const _: [(); 276] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET17f2abdf03)];
const _: [(); 280] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET399c840115)];
const _: [(); 284] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET1a1d89d417)];
const _: [(); 288] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETb932033f50)];
const _: [(); 292] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, hash)];
const _: [(); 296] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, bif)];
const _: [(); 300] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, ack_thresh)];
const _: [(); 304] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNETb5f5519502)];
const _: [(); 308] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET6e1a4eaf09)];
const _: [(); 310] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET7c894c2f8f)];
const _: [(); 312] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET1e9d25d9ff)];
const _: [(); 314] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET29c6349349)];
const _: [(); 315] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, mux_id)];
const _: [(); 316] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET0dc393a345)];
const _: [(); 317] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET0bfc2b2c85)];
const _: [(); 318] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET8a4e1d5aaa)];
const _: [(); 319] = [(); core::mem::offset_of!(DATARMNET6c78e47d24, DATARMNET87636d0152)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET80e227e008 {
    pub DATARMNET035f475d5c: u8, // offset=0
    pub DATARMNETcfb5dc7296: u8, // offset=1
}
unsafe impl Sync for DATARMNET80e227e008 {}
const _: [(); 2] = [(); core::mem::size_of::<DATARMNET80e227e008>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNET80e227e008>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET80e227e008, DATARMNET035f475d5c)];
const _: [(); 1] = [(); core::mem::offset_of!(DATARMNET80e227e008, DATARMNETcfb5dc7296)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET837c876a22 {
    pub DATARMNET8c11bd9466: u32, // offset=0
    pub DATARMNET87636d0152: u32, // offset=4
}
unsafe impl Sync for DATARMNET837c876a22 {}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNET837c876a22>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNET837c876a22>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET837c876a22, DATARMNET8c11bd9466)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNET837c876a22, DATARMNET87636d0152)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNET9b44b71ee9 {
    pub DATARMNET4eb77c78e6: u64, // offset=0
    pub DATARMNET257fc4b2d4: u64, // offset=8
    pub DATARMNET0763436b8d: list_head, // offset=16
    pub ep: *mut net_device, // offset=32
    pub DATARMNET5af04d0405: [i32; 8], // offset=40
    pub DATARMNET7167e10d99: [i32; 8], // offset=72
    pub DATARMNET24a91635db: u16, // offset=104
    pub DATARMNET1a1d89d417: u16, // offset=106
    pub DATARMNET9fb369ce5f: u16, // offset=108
    pub DATARMNET4a4e6f66b5: u8, // offset=110
    _pad_0: [u8; 1],
    pub DATARMNET6bda8fe27e: i32, // offset=112
    pub DATARMNET121a654efd: i32, // offset=116
    pub DATARMNETd7a83774f8: i32, // offset=120
    pub DATARMNET847276e5af: i32, // offset=124
}
unsafe impl Sync for DATARMNET9b44b71ee9 {}
const _: [(); 128] = [(); core::mem::size_of::<DATARMNET9b44b71ee9>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNET9b44b71ee9>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET4eb77c78e6)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET257fc4b2d4)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET0763436b8d)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, ep)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET5af04d0405)];
const _: [(); 72] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET7167e10d99)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET24a91635db)];
const _: [(); 106] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET1a1d89d417)];
const _: [(); 108] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET9fb369ce5f)];
const _: [(); 110] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET4a4e6f66b5)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET6bda8fe27e)];
const _: [(); 116] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET121a654efd)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNETd7a83774f8)];
const _: [(); 124] = [(); core::mem::offset_of!(DATARMNET9b44b71ee9, DATARMNET847276e5af)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa034b2e60c {
    pub head: *mut sk_buff, // offset=0
    pub tail: *mut sk_buff, // offset=8
    pub DATARMNETbaa5765693: u64, // offset=16
    pub DATARMNET6215127f48: u32, // offset=24
    pub DATARMNET35234676d4: u32, // offset=28
}
unsafe impl Sync for DATARMNETa034b2e60c {}
const _: [(); 32] = [(); core::mem::size_of::<DATARMNETa034b2e60c>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa034b2e60c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa034b2e60c, head)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETa034b2e60c, tail)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETa034b2e60c, DATARMNETbaa5765693)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNETa034b2e60c, DATARMNET6215127f48)];
const _: [(); 28] = [(); core::mem::offset_of!(DATARMNETa034b2e60c, DATARMNET35234676d4)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa144e2bd00 {
    pub DATARMNET1150269da2: delayed_work, // offset=0
}
unsafe impl Sync for DATARMNETa144e2bd00 {}
const _: [(); 88] = [(); core::mem::size_of::<DATARMNETa144e2bd00>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa144e2bd00>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa144e2bd00, DATARMNET1150269da2)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa41d4c4a12 {
    pub data: *mut u8, // offset=0
    pub refcnt: refcount_struct, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for DATARMNETa41d4c4a12 {}
const _: [(); 16] = [(); core::mem::size_of::<DATARMNETa41d4c4a12>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa41d4c4a12>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa41d4c4a12, data)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETa41d4c4a12, refcnt)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa52c09a590 {
    pub DATARMNET6f898987df: list_head, // offset=0
    pub DATARMNET324c1a8f98: u64, // offset=16
    pub DATARMNET253a9fc708: u64, // offset=24
    pub DATARMNETbb80fccd97: u64, // offset=32
    pub hash: u32, // offset=40
    pub bif: u32, // offset=44
    pub ack_thresh: u32, // offset=48
    pub DATARMNET42a992465f: u16, // offset=52
    _pad_0: [u8; 2],
}
unsafe impl Sync for DATARMNETa52c09a590 {}
const _: [(); 56] = [(); core::mem::size_of::<DATARMNETa52c09a590>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa52c09a590>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa52c09a590, DATARMNET6f898987df)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETa52c09a590, DATARMNET324c1a8f98)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNETa52c09a590, DATARMNET253a9fc708)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETa52c09a590, DATARMNETbb80fccd97)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNETa52c09a590, hash)];
const _: [(); 44] = [(); core::mem::offset_of!(DATARMNETa52c09a590, bif)];
const _: [(); 48] = [(); core::mem::offset_of!(DATARMNETa52c09a590, ack_thresh)];
const _: [(); 52] = [(); core::mem::offset_of!(DATARMNETa52c09a590, DATARMNET42a992465f)];

// module-local | clang sizeof=1584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa6b20d7e8b {
    pub DATARMNET6fd692fc7a: hrtimer, // offset=0
    pub DATARMNET645fb3b468: hrtimer, // offset=80
    pub hrtimer_wake: hrtimer, // offset=160
    pub DATARMNET533dba0f29: hrtimer, // offset=240
    pub DATARMNET08dbb5ab35: rmnet_map_dl_ind, // offset=320
    pub DATARMNET6b783c98fe: rmnet_map_pb_ind, // offset=360
    pub rmnet_idl_ind_cb: qmi_rmnet_ps_ind, // offset=392
    pub port: *mut rmnet_port, // offset=424
    pub DATARMNET132b9c7dc4: [DATARMNETa6f2d499b2; 8], // offset=432
    pub DATARMNETc252a1f55d: i64, // offset=1520
    pub DATARMNETa2e32cdd3a: i64, // offset=1528
    pub DATARMNET64bb8a8f57: atomic64_t, // offset=1536
    pub DATARMNETdd3caf9200: i64, // offset=1544
    pub ws: *mut wakeup_source, // offset=1552
    pub DATARMNETfeee6933fc: u16, // offset=1560
    pub DATARMNET85a9848b29: u16, // offset=1562
    pub DATARMNET110549da6f: u8, // offset=1564
    pub DATARMNET9c869c1ec2: u8, // offset=1565
    pub DATARMNETd9cfd2812b: u8, // offset=1566
    pub DATARMNET34097703c8: u8, // offset=1567
    pub DATARMNETfc89d842ae: u8, // offset=1568
    pub DATARMNET6fe0db3a49: u8, // offset=1569
    pub DATARMNETba3f7a11ef: u8, // offset=1570
    pub map_mask: u8, // offset=1571
    pub map_len: u8, // offset=1572
    pub DATARMNET5c24e1df05: u8, // offset=1573
    pub DATARMNET6625085b71: u8, // offset=1574
    pub DATARMNET7d667e828e: u8, // offset=1575
    pub DATARMNET2f954f58f8: u8, // offset=1576
    pub DATARMNETf510b48c29: u8, // offset=1577
    pub DATARMNET637025ccc1: u8, // offset=1578
    pub DATARMNET75af9f3c31: u8, // offset=1579
    pub DATARMNETe306607c08: u32, // offset=1580
}
unsafe impl Sync for DATARMNETa6b20d7e8b {}
const _: [(); 1584] = [(); core::mem::size_of::<DATARMNETa6b20d7e8b>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa6b20d7e8b>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET6fd692fc7a)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET645fb3b468)];
const _: [(); 160] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, hrtimer_wake)];
const _: [(); 240] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET533dba0f29)];
const _: [(); 320] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET08dbb5ab35)];
const _: [(); 360] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET6b783c98fe)];
const _: [(); 392] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, rmnet_idl_ind_cb)];
const _: [(); 424] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, port)];
const _: [(); 432] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET132b9c7dc4)];
const _: [(); 1520] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETc252a1f55d)];
const _: [(); 1528] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETa2e32cdd3a)];
const _: [(); 1536] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET64bb8a8f57)];
const _: [(); 1544] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETdd3caf9200)];
const _: [(); 1552] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, ws)];
const _: [(); 1560] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETfeee6933fc)];
const _: [(); 1562] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET85a9848b29)];
const _: [(); 1564] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET110549da6f)];
const _: [(); 1565] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET9c869c1ec2)];
const _: [(); 1566] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETd9cfd2812b)];
const _: [(); 1567] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET34097703c8)];
const _: [(); 1568] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETfc89d842ae)];
const _: [(); 1569] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET6fe0db3a49)];
const _: [(); 1570] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETba3f7a11ef)];
const _: [(); 1571] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, map_mask)];
const _: [(); 1572] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, map_len)];
const _: [(); 1573] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET5c24e1df05)];
const _: [(); 1574] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET6625085b71)];
const _: [(); 1575] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET7d667e828e)];
const _: [(); 1576] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET2f954f58f8)];
const _: [(); 1577] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETf510b48c29)];
const _: [(); 1578] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET637025ccc1)];
const _: [(); 1579] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNET75af9f3c31)];
const _: [(); 1580] = [(); core::mem::offset_of!(DATARMNETa6b20d7e8b, DATARMNETe306607c08)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETa6f2d499b2 {
    pub DATARMNET758a55f103: hrtimer, // offset=0
    pub DATARMNET33110a3ff5: work_struct, // offset=80
    pub DATARMNET251b97a380: timespec64, // offset=112
    pub DATARMNETe61d62310f: i32, // offset=128
    pub DATARMNET42c3ecbd5e: u8, // offset=132
    _pad_0: [u8; 3],
}
unsafe impl Sync for DATARMNETa6f2d499b2 {}
const _: [(); 136] = [(); core::mem::size_of::<DATARMNETa6f2d499b2>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETa6f2d499b2>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETa6f2d499b2, DATARMNET758a55f103)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETa6f2d499b2, DATARMNET33110a3ff5)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNETa6f2d499b2, DATARMNET251b97a380)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNETa6f2d499b2, DATARMNETe61d62310f)];
const _: [(); 132] = [(); core::mem::offset_of!(DATARMNETa6f2d499b2, DATARMNET42c3ecbd5e)];

// module-local | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETbf4d34b241 {
    pub DATARMNETea422561ef: __anon_rec_7ac762757ce5, // offset=0
    pub DATARMNET53d5f671f0: __anon_rec_b86f0a96c68e, // offset=16
    pub src_port: u16, // offset=32
    pub DATARMNET5a5907dd87: u16, // offset=34
    pub DATARMNET1e49bc75c8: u16, // offset=36
    pub DATARMNET1c959e10ca: u16, // offset=38
    pub DATARMNET1819cae4a3: u8, // offset=40
    pub DATARMNETb035edcfb9: u8, // offset=41
    pub proto: u8, // offset=42
    pub DATARMNET8b5ace4a98: u8, // offset=43
    pub DATARMNET602389fe52: u8, // offset=44
    pub DATARMNETc2d5c71ce1: u8, // offset=45
    pub seq: u8, // offset=46
    pub DATARMNET969cfb9094: u8, // offset=47
}
unsafe impl Sync for DATARMNETbf4d34b241 {}
const _: [(); 48] = [(); core::mem::size_of::<DATARMNETbf4d34b241>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETbf4d34b241>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNETea422561ef)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET53d5f671f0)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, src_port)];
const _: [(); 34] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET5a5907dd87)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET1e49bc75c8)];
const _: [(); 38] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET1c959e10ca)];
const _: [(); 40] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET1819cae4a3)];
const _: [(); 41] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNETb035edcfb9)];
const _: [(); 42] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, proto)];
const _: [(); 43] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET8b5ace4a98)];
const _: [(); 44] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET602389fe52)];
const _: [(); 45] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNETc2d5c71ce1)];
const _: [(); 46] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, seq)];
const _: [(); 47] = [(); core::mem::offset_of!(DATARMNETbf4d34b241, DATARMNET969cfb9094)];

// module-local | clang sizeof=117 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNETc13d990bf1 {
    pub ip_hdr: __anon_rec_429b1d797085, // offset=0
    _pad_0: [u8; 20],
    pub DATARMNET324c1a8f98: u64, // offset=60
    pub DATARMNET253a9fc708: u64, // offset=68
    pub DATARMNETbb80fccd97: u64, // offset=76
    pub DATARMNET95266642d1: u64, // offset=84
    pub DATARMNET0d682bcb29: u64, // offset=92
    pub DATARMNET20e8fc9db8: u64, // offset=100
    pub hash: u32, // offset=108
    pub DATARMNET42a992465f: u16, // offset=112
    pub trans_proto: u16, // offset=114
    pub mux_id: u8, // offset=116
}
unsafe impl Sync for DATARMNETc13d990bf1 {}
impl DATARMNETc13d990bf1 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_DATARMNETe33b41dad9(this: *mut Self) -> *mut __anon_rec_1fc5c60fac9c {
        (this as *mut u8).add(40) as *mut __anon_rec_1fc5c60fac9c
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_DATARMNETe33b41dad9(this: *const Self) -> __anon_rec_1fc5c60fac9c {
        core::ptr::read_unaligned((this as *const u8).add(40) as *const __anon_rec_1fc5c60fac9c)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_DATARMNETe33b41dad9(this: *mut Self, __val: __anon_rec_1fc5c60fac9c) {
        core::ptr::write_unaligned((this as *mut u8).add(40) as *mut __anon_rec_1fc5c60fac9c, __val);
    }
}
const _: [(); 117] = [(); core::mem::size_of::<DATARMNETc13d990bf1>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNETc13d990bf1>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, ip_hdr)];
const _: [(); 60] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET324c1a8f98)];
const _: [(); 68] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET253a9fc708)];
const _: [(); 76] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNETbb80fccd97)];
const _: [(); 84] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET95266642d1)];
const _: [(); 92] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET0d682bcb29)];
const _: [(); 100] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET20e8fc9db8)];
const _: [(); 108] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, hash)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, DATARMNET42a992465f)];
const _: [(); 114] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, trans_proto)];
const _: [(); 116] = [(); core::mem::offset_of!(DATARMNETc13d990bf1, mux_id)];

// module-local | clang sizeof=1472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETc8fdbf9c85 {
    pub DATARMNET73464778dc: [DATARMNET228056d4b7; 8], // offset=0
    pub DATARMNET68714ac92c: i64, // offset=1216
    pub DATARMNET601156672d: u64, // offset=1224
    pub DATARMNETbfe25a2160: u64, // offset=1232
    pub DATARMNET4947607c52: u64, // offset=1240
    pub DATARMNET903a2cea81: u64, // offset=1248
    pub DATARMNET3067b3dafd: u64, // offset=1256
    pub DATARMNET47334112aa: u64, // offset=1264
    pub DATARMNET9853a006ae: u64, // offset=1272
    pub DATARMNETde6a309f37: u64, // offset=1280
    pub DATARMNETc589c49a2e: u64, // offset=1288
    pub DATARMNET27c3925eff: u64, // offset=1296
    pub DATARMNET8233cb4988: u64, // offset=1304
    pub DATARMNET7fc41d655d: u64, // offset=1312
    pub rx_bytes: u64, // offset=1320
    pub DATARMNET57f040bb2c: u64, // offset=1328
    pub DATARMNET324c1a8f98: u64, // offset=1336
    pub DATARMNETbb80fccd97: u64, // offset=1344
    pub DATARMNET0d682bcb29: u64, // offset=1352
    pub DATARMNET20e8fc9db8: u64, // offset=1360
    pub DATARMNET9fb369ce5f: u32, // offset=1368
    pub DATARMNET399c840115: u32, // offset=1372
    pub DATARMNET1a1d89d417: u32, // offset=1376
    pub DATARMNETb932033f50: u32, // offset=1380
    pub DATARMNET5af04d0405: [i32; 8], // offset=1384
    pub DATARMNET7167e10d99: [i32; 8], // offset=1416
    pub DATARMNET6bda8fe27e: i32, // offset=1448
    pub DATARMNET121a654efd: i32, // offset=1452
    pub DATARMNETd7a83774f8: i32, // offset=1456
    pub DATARMNET847276e5af: i32, // offset=1460
    pub flows: i32, // offset=1464
    pub cpus: u8, // offset=1468
    _pad_0: [u8; 3],
}
unsafe impl Sync for DATARMNETc8fdbf9c85 {}
const _: [(); 1472] = [(); core::mem::size_of::<DATARMNETc8fdbf9c85>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETc8fdbf9c85>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET73464778dc)];
const _: [(); 1216] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET68714ac92c)];
const _: [(); 1224] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET601156672d)];
const _: [(); 1232] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETbfe25a2160)];
const _: [(); 1240] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET4947607c52)];
const _: [(); 1248] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET903a2cea81)];
const _: [(); 1256] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET3067b3dafd)];
const _: [(); 1264] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET47334112aa)];
const _: [(); 1272] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET9853a006ae)];
const _: [(); 1280] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETde6a309f37)];
const _: [(); 1288] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETc589c49a2e)];
const _: [(); 1296] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET27c3925eff)];
const _: [(); 1304] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET8233cb4988)];
const _: [(); 1312] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET7fc41d655d)];
const _: [(); 1320] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, rx_bytes)];
const _: [(); 1328] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET57f040bb2c)];
const _: [(); 1336] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET324c1a8f98)];
const _: [(); 1344] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETbb80fccd97)];
const _: [(); 1352] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET0d682bcb29)];
const _: [(); 1360] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET20e8fc9db8)];
const _: [(); 1368] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET9fb369ce5f)];
const _: [(); 1372] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET399c840115)];
const _: [(); 1376] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET1a1d89d417)];
const _: [(); 1380] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETb932033f50)];
const _: [(); 1384] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET5af04d0405)];
const _: [(); 1416] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET7167e10d99)];
const _: [(); 1448] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET6bda8fe27e)];
const _: [(); 1452] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET121a654efd)];
const _: [(); 1456] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNETd7a83774f8)];
const _: [(); 1460] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, DATARMNET847276e5af)];
const _: [(); 1464] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, flows)];
const _: [(); 1468] = [(); core::mem::offset_of!(DATARMNETc8fdbf9c85, cpus)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETe176be7f7c {
    pub DATARMNET7287946e7b: list_head, // offset=0
    pub ip_hdr: __anon_rec_15590cb3d75d, // offset=16
    pub DATARMNETe33b41dad9: __anon_rec_d6aaabd05c3f, // offset=56
    _pad_0: [u8; 4],
    pub DATARMNET324c1a8f98: u64, // offset=80
    pub DATARMNET253a9fc708: u64, // offset=88
    pub DATARMNETbb80fccd97: u64, // offset=96
    pub DATARMNET95266642d1: u64, // offset=104
    pub DATARMNET0d682bcb29: u64, // offset=112
    pub DATARMNET20e8fc9db8: u64, // offset=120
    pub hash: u32, // offset=128
    pub DATARMNET42a992465f: u16, // offset=132
    pub trans_proto: u16, // offset=134
    pub mux_id: u8, // offset=136
    pub DATARMNETda8e8ae7ed: u8, // offset=137
    _pad_1: [u8; 6],
}
unsafe impl Sync for DATARMNETe176be7f7c {}
const _: [(); 144] = [(); core::mem::size_of::<DATARMNETe176be7f7c>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETe176be7f7c>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET7287946e7b)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, ip_hdr)];
const _: [(); 56] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNETe33b41dad9)];
const _: [(); 80] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET324c1a8f98)];
const _: [(); 88] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET253a9fc708)];
const _: [(); 96] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNETbb80fccd97)];
const _: [(); 104] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET95266642d1)];
const _: [(); 112] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET0d682bcb29)];
const _: [(); 120] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET20e8fc9db8)];
const _: [(); 128] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, hash)];
const _: [(); 132] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNET42a992465f)];
const _: [(); 134] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, trans_proto)];
const _: [(); 136] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, mux_id)];
const _: [(); 137] = [(); core::mem::offset_of!(DATARMNETe176be7f7c, DATARMNETda8e8ae7ed)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETe5f1cf1a69 {
    pub DATARMNETaf3d356342: u32, // offset=0
    pub DATARMNET43a8300dfd: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for DATARMNETe5f1cf1a69 {}
const _: [(); 8] = [(); core::mem::size_of::<DATARMNETe5f1cf1a69>()];
const _: [(); 4] = [(); core::mem::align_of::<DATARMNETe5f1cf1a69>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETe5f1cf1a69, DATARMNETaf3d356342)];
const _: [(); 4] = [(); core::mem::offset_of!(DATARMNETe5f1cf1a69, DATARMNET43a8300dfd)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DATARMNETe600c5b727 {
    pub DATARMNET3dc4262f53: list_head, // offset=0
    pub DATARMNETae196235f2: u32, // offset=16
    pub qtail: u32, // offset=20
    pub DATARMNET96571b28de: u32, // offset=24
    pub DATARMNET4133fc9428: u32, // offset=28
    pub seg: u32, // offset=32
    pub DATARMNETef866573e0: u8, // offset=36
    pub DATARMNET1e1f197118: u8, // offset=37
    pub DATARMNET72067bf727: u8, // offset=38
    _pad_0: [u8; 1],
}
unsafe impl Sync for DATARMNETe600c5b727 {}
const _: [(); 40] = [(); core::mem::size_of::<DATARMNETe600c5b727>()];
const _: [(); 8] = [(); core::mem::align_of::<DATARMNETe600c5b727>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNET3dc4262f53)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNETae196235f2)];
const _: [(); 20] = [(); core::mem::offset_of!(DATARMNETe600c5b727, qtail)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNET96571b28de)];
const _: [(); 28] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNET4133fc9428)];
const _: [(); 32] = [(); core::mem::offset_of!(DATARMNETe600c5b727, seg)];
const _: [(); 36] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNETef866573e0)];
const _: [(); 37] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNET1e1f197118)];
const _: [(); 38] = [(); core::mem::offset_of!(DATARMNETe600c5b727, DATARMNET72067bf727)];

// module-local | clang sizeof=30 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct DATARMNETf44cda1bf2 {
    pub DATARMNET324c1a8f98: u64, // offset=0
    pub DATARMNET253a9fc708: u64, // offset=8
    pub DATARMNETbb80fccd97: u64, // offset=16
    pub hash: u32, // offset=24
    pub DATARMNET42a992465f: u16, // offset=28
}
unsafe impl Sync for DATARMNETf44cda1bf2 {}
const _: [(); 30] = [(); core::mem::size_of::<DATARMNETf44cda1bf2>()];
const _: [(); 1] = [(); core::mem::align_of::<DATARMNETf44cda1bf2>()];
const _: [(); 0] = [(); core::mem::offset_of!(DATARMNETf44cda1bf2, DATARMNET324c1a8f98)];
const _: [(); 8] = [(); core::mem::offset_of!(DATARMNETf44cda1bf2, DATARMNET253a9fc708)];
const _: [(); 16] = [(); core::mem::offset_of!(DATARMNETf44cda1bf2, DATARMNETbb80fccd97)];
const _: [(); 24] = [(); core::mem::offset_of!(DATARMNETf44cda1bf2, hash)];
const _: [(); 28] = [(); core::mem::offset_of!(DATARMNETf44cda1bf2, DATARMNET42a992465f)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_056be70743d2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_056be70743d2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_056be70743d2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_056be70743d2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_056be7101b2e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_056be7101b2e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_056be7101b2e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_056be7101b2e>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0cdba33b6e73 {
    pub __val: *mut rps_map,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0cdba33b6e73 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0cdba33b6e73>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0cdba33b6e73>()];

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
pub struct __anon_rec_0f6bc97ac645 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0f6bc97ac645 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0f6bc97ac645>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0f6bc97ac645>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0f6bc98aec78 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0f6bc98aec78 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0f6bc98aec78>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0f6bc98aec78>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_108c52a4a254 {
    pub tp: tcphdr,
    pub up: udphdr,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_108c52a4a254 {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_108c52a4a254>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_108c52a4a254>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_15590cb3d75d {
    pub DATARMNETac9bbaad7c: iphdr,
    pub DATARMNET1688a97aa4: ipv6hdr,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_15590cb3d75d {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_15590cb3d75d>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_15590cb3d75d>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_1fc5c60fac9c {
    pub tp: tcphdr,
    pub up: udphdr,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_1fc5c60fac9c {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_1fc5c60fac9c>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_1fc5c60fac9c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_20051cb8e39b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_20051cb8e39b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_20051cb8e39b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_20051cb8e39b>()];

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
pub struct __anon_rec_2a04fef5ff42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2a04fef5ff42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2a04fef5ff42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2a04fef5ff42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2a04fefa6af0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2a04fefa6af0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2a04fefa6af0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2a04fefa6af0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2e6bec392cfd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2e6bec392cfd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2e6bec392cfd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2e6bec392cfd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2e6bec456a59 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2e6bec456a59 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2e6bec456a59>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2e6bec456a59>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2e6bec5a7f11 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2e6bec5a7f11 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2e6bec5a7f11>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2e6bec5a7f11>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3404e12b493b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3404e12b493b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3404e12b493b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3404e12b493b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3404e1378697 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3404e1378697 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3404e1378697>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3404e1378697>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_429b1d797085 {
    pub DATARMNETac9bbaad7c: iphdr,
    pub DATARMNET1688a97aa4: ipv6hdr,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_429b1d797085 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_429b1d797085>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_429b1d797085>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_44e45cc0775f {
    pub tp: tcphdr,
    pub up: udphdr,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_44e45cc0775f {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_44e45cc0775f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_44e45cc0775f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_478623e968b0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_478623e968b0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_478623e968b0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_478623e968b0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_478623f5a60c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_478623f5a60c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_478623f5a60c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_478623f5a60c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_47862401e368 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_47862401e368 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_47862401e368>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_47862401e368>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_49052203477e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_49052203477e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_49052203477e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_49052203477e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4905221bc236 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4905221bc236 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4905221bc236>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4905221bc236>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c70a2105895 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c70a2105895 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c70a2105895>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c70a2105895>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c70a21c95f1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c70a21c95f1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c70a21c95f1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c70a21c95f1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5305042bd144 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5305042bd144 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5305042bd144>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5305042bd144>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5305043425c9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5305043425c9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5305043425c9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5305043425c9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_56bb7a42a89f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_56bb7a42a89f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_56bb7a42a89f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_56bb7a42a89f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_576bf1775384 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_576bf1775384 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_576bf1775384>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_576bf1775384>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_576bf18390e0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_576bf18390e0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_576bf18390e0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_576bf18390e0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5d04e6696fc2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5d04e6696fc2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5d04e6696fc2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5d04e6696fc2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5d04e675ad1e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5d04e675ad1e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5d04e675ad1e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5d04e675ad1e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5d04e681ea7a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5d04e681ea7a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5d04e681ea7a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5d04e681ea7a>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6517703b6498 {
    _pad_0: [u8; 2],
    pub sequence: u16, // offset=2
}
unsafe impl Sync for __anon_rec_6517703b6498 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_6517703b6498>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_6517703b6498>()];
const _: [(); 2] = [(); core::mem::offset_of!(__anon_rec_6517703b6498, sequence)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7086292b780e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7086292b780e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7086292b780e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7086292b780e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_70862937b56a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_70862937b56a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_70862937b56a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_70862937b56a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_708629408cc6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_708629408cc6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_708629408cc6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_708629408cc6>()];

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
pub struct __anon_rec_7570a5d26040 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7570a5d26040 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7570a5d26040>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7570a5d26040>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7570a5de9d9c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7570a5de9d9c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7570a5de9d9c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7570a5de9d9c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7570a5e774f8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7570a5e774f8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7570a5e774f8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7570a5e774f8>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_7ac762757ce5 {
    pub daddr: u32,
    pub v6_daddr: in6_addr,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_7ac762757ce5 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_7ac762757ce5>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_7ac762757ce5>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7fbb7f29991d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7fbb7f29991d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7fbb7f29991d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7fbb7f29991d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7fbb7f2a1bf4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7fbb7f2a1bf4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7fbb7f2a1bf4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7fbb7f2a1bf4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7fbb7f467f83 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7fbb7f467f83 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7fbb7f467f83>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7fbb7f467f83>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_806bf6b57a0b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_806bf6b57a0b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_806bf6b57a0b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_806bf6b57a0b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_806bf6cdf4c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_806bf6cdf4c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_806bf6cdf4c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_806bf6cdf4c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_806bf6da321f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_806bf6da321f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_806bf6da321f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_806bf6da321f>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_85d95211c089 {
    pub echo: __anon_rec_6517703b6498,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_85d95211c089 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_85d95211c089>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_85d95211c089>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8604eb9ebeed {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8604eb9ebeed {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8604eb9ebeed>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8604eb9ebeed>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8604eba79649 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8604eba79649 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8604eba79649>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8604eba79649>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_89bb61634ec4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_89bb61634ec4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_89bb61634ec4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_89bb61634ec4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_89bb6167379b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_89bb6167379b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_89bb6167379b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_89bb6167379b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_89bb616b2072 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_89bb616b2072 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_89bb616b2072>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_89bb616b2072>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_89bb616ba349 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_89bb616ba349 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_89bb616ba349>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_89bb616ba349>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_89bb617374f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_89bb617374f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_89bb617374f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_89bb617374f7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6bd8ee2a04 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6bd8ee2a04 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6bd8ee2a04>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6bd8ee2a04>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6bd8ff55e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6bd8ff55e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6bd8ff55e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6bd8ff55e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a6bd90f7c18 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a6bd90f7c18 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a6bd90f7c18>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a6bd90f7c18>()];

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
pub struct __anon_rec_991d4e1831f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_991d4e1831f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_991d4e1831f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_991d4e1831f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_99862e2be8f2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_99862e2be8f2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_99862e2be8f2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_99862e2be8f2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_99862e38264e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_99862e38264e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_99862e38264e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_99862e38264e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_99862e4463aa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_99862e4463aa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_99862e4463aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_99862e4463aa>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_9f771425ae4a {
    pub DATARMNETac9bbaad7c: iphdr,
    pub DATARMNET1688a97aa4: ipv6hdr,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_9f771425ae4a {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_9f771425ae4a>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_9f771425ae4a>()];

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
pub struct __anon_rec_a3861060b014 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a3861060b014 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a3861060b014>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a3861060b014>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a96bfa98d3ca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a96bfa98d3ca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a96bfa98d3ca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a96bfa98d3ca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a96bfaa51126 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a96bfaa51126 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a96bfaa51126>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a96bfaa51126>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_af04f0dce574 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_af04f0dce574 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_af04f0dce574>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_af04f0dce574>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_af04f0f1fa2c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_af04f0f1fa2c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_af04f0f1fa2c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_af04f0f1fa2c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_af04f0fe3788 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_af04f0fe3788 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_af04f0fe3788>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_af04f0fe3788>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b36bde40e26c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b36bde40e26c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b36bde40e26c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b36bde40e26c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b36bde49b9c8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b36bde49b9c8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b36bde49b9c8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b36bde49b9c8>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b86f0a96c68e {
    pub saddr: u32,
    pub v6_saddr: in6_addr,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_b86f0a96c68e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_b86f0a96c68e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_b86f0a96c68e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc577033784b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc577033784b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc577033784b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc577033784b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c010a5833f83 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c010a5833f83 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c010a5833f83>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c010a5833f83>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c2863365a3cb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c2863365a3cb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c2863365a3cb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c2863365a3cb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c2863371e127 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c2863371e127 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c2863371e127>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c2863371e127>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_caa1bdb3535e {
    pub u6_addr32: [u32; 4],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_caa1bdb3535e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_caa1bdb3535e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_caa1bdb3535e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cc86159a6aed {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cc86159a6aed {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cc86159a6aed>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cc86159a6aed>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cc8615b7d42a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cc8615b7d42a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cc8615b7d42a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cc8615b7d42a>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ce8dfded6030 {
    pub tp: tcphdr,
    pub up: udphdr,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_ce8dfded6030 {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_ce8dfded6030>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_ce8dfded6030>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d05734a9c6c2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d05734a9c6c2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d05734a9c6c2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d05734a9c6c2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d05734ca95ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d05734ca95ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d05734ca95ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d05734ca95ff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d643fa941322 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d643fa941322 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d643fa941322>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d643fa941322>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d643faa0507e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d643faa0507e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d643faa0507e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d643faa0507e>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_d6aaabd05c3f {
    pub tp: tcphdr,
    pub up: udphdr,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_d6aaabd05c3f {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_d6aaabd05c3f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_d6aaabd05c3f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d804f4c03f33 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d804f4c03f33 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d804f4c03f33>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d804f4c03f33>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dc6be2036cee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dc6be2036cee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dc6be2036cee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dc6be2036cee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dc6be2139321 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dc6be2139321 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dc6be2139321>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dc6be2139321>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_e2dea64e9a14 {
    pub DATARMNETac9bbaad7c: iphdr,
    pub DATARMNET1688a97aa4: ipv6hdr,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_e2dea64e9a14 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_e2dea64e9a14>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_e2dea64e9a14>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e66bc5a792b9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e66bc5a792b9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e66bc5a792b9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e66bc5a792b9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e66bc5b06a15 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e66bc5b06a15 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e66bc5b06a15>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e66bc5b06a15>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e66bc5bca771 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e66bc5bca771 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e66bc5bca771>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e66bc5bca771>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_ee4f964feb8e {
    pub u_echo: icmpv6_echo,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_ee4f964feb8e {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_ee4f964feb8e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_ee4f964feb8e>()];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ef3011244141 {
    pub DATARMNETac9bbaad7c: iphdr,
    pub DATARMNET1688a97aa4: ipv6hdr,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_ef3011244141 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_ef3011244141>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_ef3011244141>()];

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

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f22c8806b7ab {
    pub seq_num: u32, // offset=0
    pub start_end_seq_num: u32, // offset=4
    pub row_bytes_pending: u32, // offset=8
    pub fc_bytes_pending: u32, // offset=12
}
unsafe impl Sync for __anon_rec_f22c8806b7ab {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_f22c8806b7ab>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_f22c8806b7ab>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, seq_num)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, start_end_seq_num)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, row_bytes_pending)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_f22c8806b7ab, fc_bytes_pending)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa7097940b87 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa7097940b87 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa7097940b87>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa7097940b87>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub protocol: u16,
    pub hash: u32,
    pub priority: u32,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
impl __anon_rec_fc4048c2939f {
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

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_freq {
    pub DATARMNET103c8d34fe: u32, // offset=0
    pub DATARMNET1159aa2cb6: u32, // offset=4
}
unsafe impl Sync for cpu_freq {}
const _: [(); 8] = [(); core::mem::size_of::<cpu_freq>()];
const _: [(); 4] = [(); core::mem::align_of::<cpu_freq>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpu_freq, DATARMNET103c8d34fe)];
const _: [(); 4] = [(); core::mem::offset_of!(cpu_freq, DATARMNET1159aa2cb6)];

// kernel-abi | clang sizeof=768 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpufreq_policy {
    _pad_0: [u8; 144],
    pub constraints: freq_constraints, // offset=144
    _pad_1: [u8; 464],
}
unsafe impl Sync for cpufreq_policy {}
const _: [(); 768] = [(); core::mem::size_of::<cpufreq_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<cpufreq_policy>()];
const _: [(); 144] = [(); core::mem::offset_of!(cpufreq_policy, constraints)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct freq_constraints {
    _pad_0: [u8; 160],
}
unsafe impl Sync for freq_constraints {}
const _: [(); 160] = [(); core::mem::size_of::<freq_constraints>()];
const _: [(); 8] = [(); core::mem::align_of::<freq_constraints>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct freq_qos_request {
    _pad_0: [u8; 56],
}
unsafe impl Sync for freq_qos_request {}
const _: [(); 56] = [(); core::mem::size_of::<freq_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<freq_qos_request>()];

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

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hrtimer {
    _pad_0: [u8; 80],
}
unsafe impl Sync for hrtimer {}
const _: [(); 80] = [(); core::mem::size_of::<hrtimer>()];
const _: [(); 8] = [(); core::mem::align_of::<hrtimer>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmp6hdr {
    pub icmp6_type: u8, // offset=0
    _pad_0: [u8; 3],
    pub icmp6_dataun: __anon_rec_ee4f964feb8e, // offset=4
}
unsafe impl Sync for icmp6hdr {}
const _: [(); 8] = [(); core::mem::size_of::<icmp6hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<icmp6hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(icmp6hdr, icmp6_type)];
const _: [(); 4] = [(); core::mem::offset_of!(icmp6hdr, icmp6_dataun)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmphdr {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 3],
    pub un: __anon_rec_85d95211c089, // offset=4
}
unsafe impl Sync for icmphdr {}
const _: [(); 8] = [(); core::mem::size_of::<icmphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<icmphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(icmphdr, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(icmphdr, un)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icmpv6_echo {
    _pad_0: [u8; 2],
    pub sequence: u16, // offset=2
}
unsafe impl Sync for icmpv6_echo {}
const _: [(); 4] = [(); core::mem::size_of::<icmpv6_echo>()];
const _: [(); 2] = [(); core::mem::align_of::<icmpv6_echo>()];
const _: [(); 2] = [(); core::mem::offset_of!(icmpv6_echo, sequence)];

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

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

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

// kernel-abi | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ipv6_opt_hdr {
    pub nexthdr: u8, // offset=0
    _pad_0: [u8; 1],
}
unsafe impl Sync for ipv6_opt_hdr {}
const _: [(); 2] = [(); core::mem::size_of::<ipv6_opt_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<ipv6_opt_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipv6_opt_hdr, nexthdr)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kgid_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kgid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kgid_t>()];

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
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct net {
    _pad_0: [u8; 1024],
    pub ipv4: netns_ipv4, // offset=1024
    _pad_1: [u8; 2560],
}
unsafe impl Sync for net {}
const _: [(); 4544] = [(); core::mem::size_of::<net>()];
const _: [(); 64] = [(); core::mem::align_of::<net>()];
const _: [(); 1024] = [(); core::mem::offset_of!(net, ipv4)];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 232],
    pub _rx: *mut netdev_rx_queue, // offset=232
    _pad_1: [u8; 40],
    pub name: [u8; 16], // offset=280
    _pad_2: [u8; 2520],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 232] = [(); core::mem::offset_of!(net_device, _rx)];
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

// kernel-abi | clang sizeof=256 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct netdev_rx_queue {
    _pad_0: [u8; 64],
    pub rps_map: *mut rps_map, // offset=64
    _pad_1: [u8; 184],
}
unsafe impl Sync for netdev_rx_queue {}
const _: [(); 256] = [(); core::mem::size_of::<netdev_rx_queue>()];
const _: [(); 64] = [(); core::mem::align_of::<netdev_rx_queue>()];
const _: [(); 64] = [(); core::mem::offset_of!(netdev_rx_queue, rps_map)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_callback {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_callback {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_callback>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_callback>()];

// kernel-abi | clang sizeof=960 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct netns_ipv4 {
    _pad_0: [u8; 20],
    pub sysctl_tcp_wmem: [i32; 3], // offset=20
    _pad_1: [u8; 12],
    pub sysctl_tcp_rmem: [i32; 3], // offset=44
    _pad_2: [u8; 904],
}
unsafe impl Sync for netns_ipv4 {}
const _: [(); 960] = [(); core::mem::size_of::<netns_ipv4>()];
const _: [(); 64] = [(); core::mem::align_of::<netns_ipv4>()];
const _: [(); 20] = [(); core::mem::offset_of!(netns_ipv4, sysctl_tcp_wmem)];
const _: [(); 44] = [(); core::mem::offset_of!(netns_ipv4, sysctl_tcp_rmem)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    pub validation_type: u8, // offset=1
    pub len: u16, // offset=2
    _pad_0: [u8; 4],
    pub min: i16, // offset=8
    pub max: i16, // offset=10
    _pad_1: [u8; 4],
}
unsafe impl Sync for nla_policy {}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(nla_policy, validation_type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];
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

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 8],
    pub proc_open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=8
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 8],
    pub proc_write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_2: [u8; 8],
    pub proc_release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=48
    _pad_3: [u8; 16],
    pub proc_mmap: Option<unsafe extern "C" fn(*mut file, *mut vm_area_struct) -> i32>, // offset=72
    _pad_4: [u8; 8],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(proc_ops, proc_open)];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 32] = [(); core::mem::offset_of!(proc_ops, proc_write)];
const _: [(); 48] = [(); core::mem::offset_of!(proc_ops, proc_release)];
const _: [(); 72] = [(); core::mem::offset_of!(proc_ops, proc_mmap)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct refcount_struct {
    _pad_0: [u8; 4],
}
unsafe impl Sync for refcount_struct {}
const _: [(); 4] = [(); core::mem::size_of::<refcount_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<refcount_struct>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_coal_close_stats {
    _pad_0: [u8; 8],
    pub ip_miss: u64, // offset=8
    _pad_1: [u8; 40],
    pub hw_evict: u64, // offset=56
    _pad_2: [u8; 8],
}
unsafe impl Sync for rmnet_coal_close_stats {}
const _: [(); 72] = [(); core::mem::size_of::<rmnet_coal_close_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_coal_close_stats>()];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_coal_close_stats, ip_miss)];
const _: [(); 56] = [(); core::mem::offset_of!(rmnet_coal_close_stats, hw_evict)];

// kernel-abi | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_coal_stats {
    _pad_0: [u8; 8],
    pub coal_pkts: u64, // offset=8
    _pad_1: [u8; 48],
    pub close: rmnet_coal_close_stats, // offset=64
    _pad_2: [u8; 128],
    pub coal_tcp: u64, // offset=264
    pub coal_tcp_bytes: u64, // offset=272
    pub coal_udp: u64, // offset=280
    pub coal_udp_bytes: u64, // offset=288
}
unsafe impl Sync for rmnet_coal_stats {}
const _: [(); 296] = [(); core::mem::size_of::<rmnet_coal_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_coal_stats>()];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_pkts)];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_coal_stats, close)];
const _: [(); 264] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_tcp)];
const _: [(); 272] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_tcp_bytes)];
const _: [(); 280] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_udp)];
const _: [(); 288] = [(); core::mem::offset_of!(rmnet_coal_stats, coal_udp_bytes)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_pb_ind {
    pub priority: u8, // offset=0
    _pad_0: [u8; 7],
    pub pb_ind_handler: Option<unsafe extern "C" fn(*mut rmnet_map_pb_ind_hdr)>, // offset=8
    _pad_1: [u8; 16],
}
unsafe impl Sync for rmnet_map_pb_ind {}
const _: [(); 32] = [(); core::mem::size_of::<rmnet_map_pb_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_map_pb_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_pb_ind, priority)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_map_pb_ind, pb_ind_handler)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_map_pb_ind_hdr {
    pub le: __anon_rec_f22c8806b7ab, // offset=0
}
unsafe impl Sync for rmnet_map_pb_ind_hdr {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_map_pb_ind_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_map_pb_ind_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_map_pb_ind_hdr, le)];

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

// kernel-abi | clang sizeof=2872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_port {
    _pad_0: [u8; 8],
    pub data_format: u32, // offset=8
    _pad_1: [u8; 2516],
    pub stats: rmnet_port_priv_stats, // offset=2528
    _pad_2: [u8; 96],
}
unsafe impl Sync for rmnet_port {}
const _: [(); 2872] = [(); core::mem::size_of::<rmnet_port>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_port>()];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_port, data_format)];
const _: [(); 2528] = [(); core::mem::offset_of!(rmnet_port, stats)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_port_priv_stats {
    _pad_0: [u8; 64],
    pub dl_hdr_total_bytes: u64, // offset=64
    pub dl_hdr_total_pkts: u64, // offset=72
    _pad_1: [u8; 144],
    pub pb_marker_seq: u64, // offset=224
    _pad_2: [u8; 16],
}
unsafe impl Sync for rmnet_port_priv_stats {}
const _: [(); 248] = [(); core::mem::size_of::<rmnet_port_priv_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_port_priv_stats>()];
const _: [(); 64] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_total_bytes)];
const _: [(); 72] = [(); core::mem::offset_of!(rmnet_port_priv_stats, dl_hdr_total_pkts)];
const _: [(); 224] = [(); core::mem::offset_of!(rmnet_port_priv_stats, pb_marker_seq)];

// kernel-abi | clang sizeof=504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_priv {
    pub mux_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub real_dev: *mut net_device, // offset=8
    _pad_1: [u8; 16],
    pub stats: rmnet_priv_stats, // offset=32
    _pad_2: [u8; 24],
}
unsafe impl Sync for rmnet_priv {}
const _: [(); 504] = [(); core::mem::size_of::<rmnet_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_priv, mux_id)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_priv, real_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(rmnet_priv, stats)];

// kernel-abi | clang sizeof=448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_priv_stats {
    _pad_0: [u8; 80],
    pub coal: rmnet_coal_stats, // offset=80
    _pad_1: [u8; 72],
}
unsafe impl Sync for rmnet_priv_stats {}
const _: [(); 448] = [(); core::mem::size_of::<rmnet_priv_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_priv_stats>()];
const _: [(); 80] = [(); core::mem::offset_of!(rmnet_priv_stats, coal)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rmnet_shs_clnt_s {
    pub config: u16, // offset=0
    pub map_mask: u16, // offset=2
    _pad_0: [u8; 12],
}
unsafe impl Sync for rmnet_shs_clnt_s {}
const _: [(); 16] = [(); core::mem::size_of::<rmnet_shs_clnt_s>()];
const _: [(); 8] = [(); core::mem::align_of::<rmnet_shs_clnt_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, config)];
const _: [(); 2] = [(); core::mem::offset_of!(rmnet_shs_clnt_s, map_mask)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rmnet_skb_cb {
    _pad_0: [u8; 1],
    pub qmap_steer: u8, // offset=1
    _pad_1: [u8; 2],
    pub coal_bytes: u32, // offset=4
    pub coal_bufsize: u32, // offset=8
    pub bif: u32, // offset=12
    pub ack_thresh: u32, // offset=16
    _pad_2: [u8; 4],
}
unsafe impl Sync for rmnet_skb_cb {}
const _: [(); 24] = [(); core::mem::size_of::<rmnet_skb_cb>()];
const _: [(); 4] = [(); core::mem::align_of::<rmnet_skb_cb>()];
const _: [(); 1] = [(); core::mem::offset_of!(rmnet_skb_cb, qmap_steer)];
const _: [(); 4] = [(); core::mem::offset_of!(rmnet_skb_cb, coal_bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(rmnet_skb_cb, coal_bufsize)];
const _: [(); 12] = [(); core::mem::offset_of!(rmnet_skb_cb, bif)];
const _: [(); 16] = [(); core::mem::offset_of!(rmnet_skb_cb, ack_thresh)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rps_map {
    pub len: u32, // offset=0
    _pad_0: [u8; 20],
    pub cpus: [u16; 0], // offset=24
}
unsafe impl Sync for rps_map {}
const _: [(); 24] = [(); core::mem::size_of::<rps_map>()];
const _: [(); 8] = [(); core::mem::align_of::<rps_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(rps_map, len)];
const _: [(); 24] = [(); core::mem::offset_of!(rps_map, cpus)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    pub next: *mut sk_buff, // offset=0
    pub prev: *mut sk_buff, // offset=8
    pub dev: *mut net_device, // offset=16
    _pad_0: [u8; 16],
    pub cb: [u8; 48], // offset=40
    _pad_1: [u8; 24],
    pub len: u32, // offset=112
    _pad_2: [u8; 24],
    pub priority: u32, // offset=140
    _pad_3: [u8; 4],
    pub hash: u32, // offset=148
    _pad_4: [u8; 24],
    pub protocol: u16, // offset=176
    _pad_5: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_6: [u8; 16],
}
unsafe impl Sync for sk_buff {}
impl sk_buff {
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
const _: [(); 0] = [(); core::mem::offset_of!(sk_buff, next)];
const _: [(); 8] = [(); core::mem::offset_of!(sk_buff, prev)];
const _: [(); 16] = [(); core::mem::offset_of!(sk_buff, dev)];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 140] = [(); core::mem::offset_of!(sk_buff, priority)];
const _: [(); 148] = [(); core::mem::offset_of!(sk_buff, hash)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff_head {
    _pad_0: [u8; 16],
    pub qlen: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for sk_buff_head {}
const _: [(); 24] = [(); core::mem::size_of::<sk_buff_head>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff_head>()];
const _: [(); 16] = [(); core::mem::offset_of!(sk_buff_head, qlen)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct skb_frag {
    _pad_0: [u8; 16],
}
unsafe impl Sync for skb_frag {}
const _: [(); 16] = [(); core::mem::size_of::<skb_frag>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_frag>()];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skb_shared_info {
    _pad_0: [u8; 2],
    pub nr_frags: u8, // offset=2
    _pad_1: [u8; 1],
    pub gso_size: u16, // offset=4
    pub gso_segs: u16, // offset=6
    _pad_2: [u8; 16],
    pub gso_type: u32, // offset=24
    _pad_3: [u8; 20],
    pub frags: [skb_frag; 17], // offset=48
}
unsafe impl Sync for skb_shared_info {}
const _: [(); 320] = [(); core::mem::size_of::<skb_shared_info>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_info>()];
const _: [(); 2] = [(); core::mem::offset_of!(skb_shared_info, nr_frags)];
const _: [(); 4] = [(); core::mem::offset_of!(skb_shared_info, gso_size)];
const _: [(); 6] = [(); core::mem::offset_of!(skb_shared_info, gso_segs)];
const _: [(); 24] = [(); core::mem::offset_of!(skb_shared_info, gso_type)];
const _: [(); 48] = [(); core::mem::offset_of!(skb_shared_info, frags)];

// kernel-abi | clang sizeof=1088 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct softnet_data {
    _pad_0: [u8; 16],
    pub process_queue: sk_buff_head, // offset=16
    _pad_1: [u8; 152],
    pub input_queue_head: u32, // offset=192
    _pad_2: [u8; 148],
    pub input_queue_tail: u32, // offset=344
    _pad_3: [u8; 4],
    pub input_pkt_queue: sk_buff_head, // offset=352
    _pad_4: [u8; 712],
}
unsafe impl Sync for softnet_data {}
const _: [(); 1088] = [(); core::mem::size_of::<softnet_data>()];
const _: [(); 64] = [(); core::mem::align_of::<softnet_data>()];
const _: [(); 16] = [(); core::mem::offset_of!(softnet_data, process_queue)];
const _: [(); 192] = [(); core::mem::offset_of!(softnet_data, input_queue_head)];
const _: [(); 344] = [(); core::mem::offset_of!(softnet_data, input_queue_tail)];
const _: [(); 352] = [(); core::mem::offset_of!(softnet_data, input_pkt_queue)];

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

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct tcphdr {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    _pad_0: [u8; 16],
}
unsafe impl Sync for tcphdr {}
const _: [(); 20] = [(); core::mem::size_of::<tcphdr>()];
const _: [(); 4] = [(); core::mem::align_of::<tcphdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcphdr, source)];
const _: [(); 2] = [(); core::mem::offset_of!(tcphdr, dest)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timespec64 {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(timespec64, tv_nsec)];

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

// kernel-abi | clang sizeof=960 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct user_namespace {
    _pad_0: [u8; 960],
}
unsafe impl Sync for user_namespace {}
const _: [(); 960] = [(); core::mem::size_of::<user_namespace>()];
const _: [(); 64] = [(); core::mem::align_of::<user_namespace>()];

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    _pad_0: [u8; 72],
    pub vm_ops: *const vm_operations_struct, // offset=72
    _pad_1: [u8; 16],
    pub vm_private_data: *mut core::ffi::c_void, // offset=96
    _pad_2: [u8; 88],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];
const _: [(); 72] = [(); core::mem::offset_of!(vm_area_struct, vm_ops)];
const _: [(); 96] = [(); core::mem::offset_of!(vm_area_struct, vm_private_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_fault {
    pub vma: *mut vm_area_struct, // offset=0
    _pad_0: [u8; 72],
    pub page: *mut page, // offset=80
    _pad_1: [u8; 24],
}
unsafe impl Sync for vm_fault {}
const _: [(); 112] = [(); core::mem::size_of::<vm_fault>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_fault>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_fault, vma)];
const _: [(); 80] = [(); core::mem::offset_of!(vm_fault, page)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_operations_struct {
    pub open: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=0
    pub close: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=8
    _pad_0: [u8; 32],
    pub fault: Option<unsafe extern "C" fn(*mut vm_fault) -> u32>, // offset=48
    _pad_1: [u8; 64],
}
unsafe impl Sync for vm_operations_struct {}
const _: [(); 120] = [(); core::mem::size_of::<vm_operations_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_operations_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_operations_struct, open)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_operations_struct, close)];
const _: [(); 48] = [(); core::mem::offset_of!(vm_operations_struct, fault)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 192],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];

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

