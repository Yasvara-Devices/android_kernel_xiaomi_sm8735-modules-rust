// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_aw882xx_aw882xx_dsp_c_80_1_
pub const MSG_PARAM_ID_0: u32 = 0 as u32;
pub const MSG_PARAM_ID_1: u32 = 1 as u32;
pub const MSG_PARAM_ID_2: u32 = 2 as u32;
pub const MSG_PARAM_ID_3: u32 = 3 as u32;
pub const MSG_PARAM_ID_MAX: u32 = 4 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum power_supply_property
pub const POWER_SUPPLY_PROP_STATUS: u32 = 0 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPE: u32 = 1 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPES: u32 = 2 as u32;
pub const POWER_SUPPLY_PROP_HEALTH: u32 = 3 as u32;
pub const POWER_SUPPLY_PROP_PRESENT: u32 = 4 as u32;
pub const POWER_SUPPLY_PROP_ONLINE: u32 = 5 as u32;
pub const POWER_SUPPLY_PROP_AUTHENTIC: u32 = 6 as u32;
pub const POWER_SUPPLY_PROP_TECHNOLOGY: u32 = 7 as u32;
pub const POWER_SUPPLY_PROP_CYCLE_COUNT: u32 = 8 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX: u32 = 9 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN: u32 = 10 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX_DESIGN: u32 = 11 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN_DESIGN: u32 = 12 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_NOW: u32 = 13 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_AVG: u32 = 14 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_OCV: u32 = 15 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_BOOT: u32 = 16 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_MAX: u32 = 17 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_NOW: u32 = 18 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_AVG: u32 = 19 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_BOOT: u32 = 20 as u32;
pub const POWER_SUPPLY_PROP_POWER_NOW: u32 = 21 as u32;
pub const POWER_SUPPLY_PROP_POWER_AVG: u32 = 22 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL_DESIGN: u32 = 23 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY_DESIGN: u32 = 24 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL: u32 = 25 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY: u32 = 26 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_NOW: u32 = 27 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_AVG: u32 = 28 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_COUNTER: u32 = 29 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT: u32 = 30 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT_MAX: u32 = 31 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE: u32 = 32 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE_MAX: u32 = 33 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT: u32 = 34 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT_MAX: u32 = 35 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_START_THRESHOLD: u32 = 36 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_END_THRESHOLD: u32 = 37 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_BEHAVIOUR: u32 = 38 as u32;
pub const POWER_SUPPLY_PROP_INPUT_CURRENT_LIMIT: u32 = 39 as u32;
pub const POWER_SUPPLY_PROP_INPUT_VOLTAGE_LIMIT: u32 = 40 as u32;
pub const POWER_SUPPLY_PROP_INPUT_POWER_LIMIT: u32 = 41 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL_DESIGN: u32 = 42 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY_DESIGN: u32 = 43 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL: u32 = 44 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY: u32 = 45 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_NOW: u32 = 46 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_AVG: u32 = 47 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY: u32 = 48 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MIN: u32 = 49 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MAX: u32 = 50 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ERROR_MARGIN: u32 = 51 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_LEVEL: u32 = 52 as u32;
pub const POWER_SUPPLY_PROP_TEMP: u32 = 53 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MAX: u32 = 54 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MIN: u32 = 55 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MIN: u32 = 56 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MAX: u32 = 57 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT: u32 = 58 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MIN: u32 = 59 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MAX: u32 = 60 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_NOW: u32 = 61 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_AVG: u32 = 62 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_NOW: u32 = 63 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_AVG: u32 = 64 as u32;
pub const POWER_SUPPLY_PROP_TYPE: u32 = 65 as u32;
pub const POWER_SUPPLY_PROP_USB_TYPE: u32 = 66 as u32;
pub const POWER_SUPPLY_PROP_SCOPE: u32 = 67 as u32;
pub const POWER_SUPPLY_PROP_PRECHARGE_CURRENT: u32 = 68 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TERM_CURRENT: u32 = 69 as u32;
pub const POWER_SUPPLY_PROP_CALIBRATE: u32 = 70 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_YEAR: u32 = 71 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_MONTH: u32 = 72 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_DAY: u32 = 73 as u32;
pub const POWER_SUPPLY_PROP_INTERNAL_RESISTANCE: u32 = 74 as u32;
pub const POWER_SUPPLY_PROP_STATE_OF_HEALTH: u32 = 75 as u32;
pub const POWER_SUPPLY_PROP_LOAD_SWITCH: u32 = 76 as u32;
pub const POWER_SUPPLY_PROP_MODEL_NAME: u32 = 77 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURER: u32 = 78 as u32;
pub const POWER_SUPPLY_PROP_SERIAL_NUMBER: u32 = 79 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0ce374625a0b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0ce374625a0b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0ce374625a0b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0ce374625a0b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0ce3746e9767 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0ce3746e9767 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0ce3746e9767>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0ce3746e9767>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1441553edf37 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1441553edf37 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1441553edf37>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1441553edf37>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_14415542c80e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_14415542c80e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_14415542c80e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_14415542c80e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_144155434ae5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_144155434ae5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_144155434ae5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_144155434ae5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1441554733bc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1441554733bc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1441554733bc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1441554733bc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1441554b1c93 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1441554b1c93 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1441554b1c93>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1441554b1c93>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1441554f056a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1441554f056a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1441554f056a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1441554f056a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1441554f8841 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1441554f8841 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1441554f8841>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1441554f8841>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_144155537118 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_144155537118 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_144155537118>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_144155537118>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub integer: __anon_rec_6006e692aa3f,
    pub enumerated: __anon_rec_7eac1c1fad43,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2ecfa3254749 {
    pub min: i64, // offset=0
    pub max: i64, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for __anon_rec_2ecfa3254749 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_2ecfa3254749>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_2ecfa3254749>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_2ecfa3254749, min)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_2ecfa3254749, max)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3d415a3ae46d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3d415a3ae46d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3d415a3ae46d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3d415a3ae46d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3d415a3ecd44 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3d415a3ecd44 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3d415a3ecd44>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3d415a3ecd44>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3d415a4338f2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3d415a4338f2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3d415a4338f2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3d415a4338f2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3f21411dbac4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3f21411dbac4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3f21411dbac4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3f21411dbac4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3f21412de0f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3f21412de0f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3f21412de0f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3f21412de0f7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57d136d0d637 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57d136d0d637 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57d136d0d637>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57d136d0d637>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57d136d92abc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57d136d92abc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57d136d92abc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57d136d92abc>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6006e692aa3f {
    pub value: [i64; 128],
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_6006e692aa3f {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_6006e692aa3f>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6006e692aa3f>()];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6ca22be85c58 {
    pub enumerated: __anon_rec_e7ba13f8c693,
    pub integer: __anon_rec_2ecfa3254749,
    pub _kforge_size_pad: [u8; 128],
}
unsafe impl Sync for __anon_rec_6ca22be85c58 {}
const _: [(); 128] = [(); core::mem::size_of::<__anon_rec_6ca22be85c58>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6ca22be85c58>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_7eac1c1fad43 {
    pub item: [u32; 128],
    pub _kforge_size_pad: [u8; 512],
}
unsafe impl Sync for __anon_rec_7eac1c1fad43 {}
const _: [(); 512] = [(); core::mem::size_of::<__anon_rec_7eac1c1fad43>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7eac1c1fad43>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81c894bafd64 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81c894bafd64 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81c894bafd64>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81c894bafd64>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81c894c2cf12 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81c894c2cf12 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81c894c2cf12>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81c894c2cf12>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81c894c73ac0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81c894c73ac0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81c894c73ac0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81c894c73ac0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81c894cf0c6e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81c894cf0c6e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81c894cf0c6e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81c894cf0c6e>()];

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
pub struct __anon_rec_aac899f4b83d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aac899f4b83d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aac899f4b83d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aac899f4b83d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aac899fc89eb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aac899fc89eb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aac899fc89eb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aac899fc89eb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aac89a1ddbff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aac89a1ddbff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aac89a1ddbff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aac89a1ddbff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3e36f626bfe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3e36f626bfe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3e36f626bfe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3e36f626bfe>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __anon_rec_e7ba13f8c693 {
    pub items: u32, // offset=0
    pub item: u32, // offset=4
    pub name: [u8; 64], // offset=8
    _pad_0: [u8; 16],
}
unsafe impl Sync for __anon_rec_e7ba13f8c693 {}
const _: [(); 88] = [(); core::mem::size_of::<__anon_rec_e7ba13f8c693>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e7ba13f8c693>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_e7ba13f8c693, items)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_e7ba13f8c693, item)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_e7ba13f8c693, name)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ede3519f87a5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ede3519f87a5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ede3519f87a5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ede3519f87a5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ede351a7dc2a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ede351a7dc2a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ede351a7dc2a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ede351a7dc2a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ede351afadd8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ede351afadd8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ede351afadd8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ede351afadd8>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ef5477240c90 {
    pub c: Option<unsafe extern "C" fn(*mut snd_kcontrol, i32, u32, *mut u32) -> i32>,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_ef5477240c90 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_ef5477240c90>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ef5477240c90>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct algo_auth_data {
    pub auth_mode: i32, // offset=0
    pub reg_crc: i32, // offset=4
    pub random: i32, // offset=8
    pub chip_id: i32, // offset=12
    pub check_result: i32, // offset=16
}
unsafe impl Sync for algo_auth_data {}
const _: [(); 20] = [(); core::mem::size_of::<algo_auth_data>()];
const _: [(); 4] = [(); core::mem::align_of::<algo_auth_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(algo_auth_data, auth_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(algo_auth_data, reg_crc)];
const _: [(); 8] = [(); core::mem::offset_of!(algo_auth_data, random)];
const _: [(); 12] = [(); core::mem::offset_of!(algo_auth_data, chip_id)];
const _: [(); 16] = [(); core::mem::offset_of!(algo_auth_data, check_result)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut attribute, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];
const _: [(); 32] = [(); core::mem::offset_of!(attribute_group, attrs)];

// module-local | clang sizeof=496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw882xx {
    pub sysclk: i32, // offset=0
    pub rate: i32, // offset=4
    pub pstream: i32, // offset=8
    pub cstream: i32, // offset=12
    pub phase_sync: u8, // offset=16
    pub dc_flag: u8, // offset=17
    pub dbg_en_prof: u8, // offset=18
    pub allow_pw: u8, // offset=19
    pub rename_flag: u32, // offset=20
    pub sync_load: u8, // offset=24
    _pad_0: [u8; 3],
    pub reset_gpio: i32, // offset=28
    pub irq_gpio: i32, // offset=32
    pub spksw_gpio: i32, // offset=36
    pub spksw_level: i32, // offset=40
    pub fw_status: u8, // offset=44
    pub fw_retry_cnt: u8, // offset=45
    pub rw_reg_addr: u8, // offset=46
    _pad_1: [u8; 1],
    pub codec: *mut snd_soc_component, // offset=48
    pub codec_ops: *mut aw_componet_codec_ops, // offset=56
    pub i2c: *mut i2c_client, // offset=64
    pub dev: *mut device, // offset=72
    pub i2c_packet: aw882xx_i2c_packet, // offset=80
    pub aw_pa: *mut aw_device, // offset=104
    pub work_queue: *mut workqueue_struct, // offset=112
    pub start_work: delayed_work, // offset=120
    pub interrupt_work: delayed_work, // offset=208
    pub dc_work: delayed_work, // offset=296
    pub fw_work: delayed_work, // offset=384
    pub lock: mutex, // offset=472
}
unsafe impl Sync for aw882xx {}
const _: [(); 496] = [(); core::mem::size_of::<aw882xx>()];
const _: [(); 8] = [(); core::mem::align_of::<aw882xx>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw882xx, sysclk)];
const _: [(); 4] = [(); core::mem::offset_of!(aw882xx, rate)];
const _: [(); 8] = [(); core::mem::offset_of!(aw882xx, pstream)];
const _: [(); 12] = [(); core::mem::offset_of!(aw882xx, cstream)];
const _: [(); 16] = [(); core::mem::offset_of!(aw882xx, phase_sync)];
const _: [(); 17] = [(); core::mem::offset_of!(aw882xx, dc_flag)];
const _: [(); 18] = [(); core::mem::offset_of!(aw882xx, dbg_en_prof)];
const _: [(); 19] = [(); core::mem::offset_of!(aw882xx, allow_pw)];
const _: [(); 20] = [(); core::mem::offset_of!(aw882xx, rename_flag)];
const _: [(); 24] = [(); core::mem::offset_of!(aw882xx, sync_load)];
const _: [(); 28] = [(); core::mem::offset_of!(aw882xx, reset_gpio)];
const _: [(); 32] = [(); core::mem::offset_of!(aw882xx, irq_gpio)];
const _: [(); 36] = [(); core::mem::offset_of!(aw882xx, spksw_gpio)];
const _: [(); 40] = [(); core::mem::offset_of!(aw882xx, spksw_level)];
const _: [(); 44] = [(); core::mem::offset_of!(aw882xx, fw_status)];
const _: [(); 45] = [(); core::mem::offset_of!(aw882xx, fw_retry_cnt)];
const _: [(); 46] = [(); core::mem::offset_of!(aw882xx, rw_reg_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(aw882xx, codec)];
const _: [(); 56] = [(); core::mem::offset_of!(aw882xx, codec_ops)];
const _: [(); 64] = [(); core::mem::offset_of!(aw882xx, i2c)];
const _: [(); 72] = [(); core::mem::offset_of!(aw882xx, dev)];
const _: [(); 80] = [(); core::mem::offset_of!(aw882xx, i2c_packet)];
const _: [(); 104] = [(); core::mem::offset_of!(aw882xx, aw_pa)];
const _: [(); 112] = [(); core::mem::offset_of!(aw882xx, work_queue)];
const _: [(); 120] = [(); core::mem::offset_of!(aw882xx, start_work)];
const _: [(); 208] = [(); core::mem::offset_of!(aw882xx, interrupt_work)];
const _: [(); 296] = [(); core::mem::offset_of!(aw882xx, dc_work)];
const _: [(); 384] = [(); core::mem::offset_of!(aw882xx, fw_work)];
const _: [(); 472] = [(); core::mem::offset_of!(aw882xx, lock)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw882xx_i2c_packet {
    pub status: u8, // offset=0
    _pad_0: [u8; 3],
    pub reg_num: u32, // offset=4
    pub reg_addr: u32, // offset=8
    _pad_1: [u8; 4],
    pub reg_data: *mut u8, // offset=16
}
unsafe impl Sync for aw882xx_i2c_packet {}
const _: [(); 24] = [(); core::mem::size_of::<aw882xx_i2c_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<aw882xx_i2c_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw882xx_i2c_packet, status)];
const _: [(); 4] = [(); core::mem::offset_of!(aw882xx_i2c_packet, reg_num)];
const _: [(); 8] = [(); core::mem::offset_of!(aw882xx_i2c_packet, reg_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(aw882xx_i2c_packet, reg_data)];

// module-local | clang sizeof=528 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_all_prof_info {
    pub prof_desc: [aw_prof_desc; 11], // offset=0
}
unsafe impl Sync for aw_all_prof_info {}
const _: [(); 528] = [(); core::mem::size_of::<aw_all_prof_info>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_all_prof_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_all_prof_info, prof_desc)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_auth_desc {
    pub reg_in: u8, // offset=0
    pub reg_out: u8, // offset=1
    _pad_0: [u8; 2],
    pub auth_mode: i32, // offset=4
    pub reg_crc: i32, // offset=8
    pub random: i32, // offset=12
    pub chip_id: i32, // offset=16
    pub check_result: i32, // offset=20
}
unsafe impl Sync for aw_auth_desc {}
const _: [(); 24] = [(); core::mem::size_of::<aw_auth_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_auth_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_auth_desc, reg_in)];
const _: [(); 1] = [(); core::mem::offset_of!(aw_auth_desc, reg_out)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_auth_desc, auth_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_auth_desc, reg_crc)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_auth_desc, random)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_auth_desc, chip_id)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_auth_desc, check_result)];

// module-local | clang sizeof=7224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_bin {
    pub p_addr: *mut u8, // offset=0
    pub all_bin_parse_num: u32, // offset=8
    pub multi_bin_parse_num: u32, // offset=12
    pub single_bin_parse_num: u32, // offset=16
    pub header_info: [bin_header_info; 100], // offset=20
    pub info: bin_container, // offset=7220
}
unsafe impl Sync for aw_bin {}
const _: [(); 7224] = [(); core::mem::size_of::<aw_bin>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_bin>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_bin, p_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_bin, all_bin_parse_num)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_bin, multi_bin_parse_num)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_bin, single_bin_parse_num)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_bin, header_info)];
const _: [(); 7220] = [(); core::mem::offset_of!(aw_bin, info)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_bstctrl_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub frc_bst: u32, // offset=8
    pub tsp_type: u32, // offset=12
    pub cfg_type: u32, // offset=16
}
unsafe impl Sync for aw_bstctrl_desc {}
const _: [(); 20] = [(); core::mem::size_of::<aw_bstctrl_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_bstctrl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_bstctrl_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_bstctrl_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_bstctrl_desc, frc_bst)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_bstctrl_desc, tsp_type)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_bstctrl_desc, cfg_type)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_cali_desc {
    pub status: u8, // offset=0
    pub mode: u8, // offset=1
    _pad_0: [u8; 2],
    pub cali_re: i32, // offset=4
    pub cali_f0: i32, // offset=8
    pub cali_q: i32, // offset=12
    pub cali_result: i8, // offset=16
    pub cali_check_st: u8, // offset=17
    _pad_1: [u8; 2],
}
unsafe impl Sync for aw_cali_desc {}
const _: [(); 20] = [(); core::mem::size_of::<aw_cali_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_cali_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_cali_desc, status)];
const _: [(); 1] = [(); core::mem::offset_of!(aw_cali_desc, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_cali_desc, cali_re)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_cali_desc, cali_f0)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_cali_desc, cali_q)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_cali_desc, cali_result)];
const _: [(); 17] = [(); core::mem::offset_of!(aw_cali_desc, cali_check_st)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_cco_mux_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub divided_val: u32, // offset=8
    pub bypass_val: u32, // offset=12
}
unsafe impl Sync for aw_cco_mux_desc {}
const _: [(); 16] = [(); core::mem::size_of::<aw_cco_mux_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_cco_mux_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_cco_mux_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_cco_mux_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_cco_mux_desc, divided_val)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_cco_mux_desc, bypass_val)];

// module-local | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_cfg_dde {
    pub r#type: u32, // offset=0
    pub dev_name: [u8; 16], // offset=4
    pub dev_index: u16, // offset=20
    pub dev_bus: u16, // offset=22
    pub dev_addr: u16, // offset=24
    pub dev_profile: u16, // offset=26
    pub data_type: u32, // offset=28
    pub data_size: u32, // offset=32
    pub data_offset: u32, // offset=36
    pub data_crc: u32, // offset=40
    pub reserve: [u32; 5], // offset=44
}
unsafe impl Sync for aw_cfg_dde {}
const _: [(); 64] = [(); core::mem::size_of::<aw_cfg_dde>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_cfg_dde>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_cfg_dde, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_cfg_dde, dev_name)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_cfg_dde, dev_index)];
const _: [(); 22] = [(); core::mem::offset_of!(aw_cfg_dde, dev_bus)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_cfg_dde, dev_addr)];
const _: [(); 26] = [(); core::mem::offset_of!(aw_cfg_dde, dev_profile)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_cfg_dde, data_type)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_cfg_dde, data_size)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_cfg_dde, data_offset)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_cfg_dde, data_crc)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_cfg_dde, reserve)];

// module-local | clang sizeof=96 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_cfg_dde_v_1_0_0_0 {
    pub r#type: u32, // offset=0
    pub dev_name: [u8; 16], // offset=4
    pub dev_index: u16, // offset=20
    pub dev_bus: u16, // offset=22
    pub dev_addr: u16, // offset=24
    pub dev_profile: u16, // offset=26
    pub data_type: u32, // offset=28
    pub data_size: u32, // offset=32
    pub data_offset: u32, // offset=36
    pub data_crc: u32, // offset=40
    pub dev_profile_str: [u8; 32], // offset=44
    pub chip_id: u32, // offset=76
    pub reserve: [u32; 4], // offset=80
}
unsafe impl Sync for aw_cfg_dde_v_1_0_0_0 {}
const _: [(); 96] = [(); core::mem::size_of::<aw_cfg_dde_v_1_0_0_0>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_cfg_dde_v_1_0_0_0>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_name)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_index)];
const _: [(); 22] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_bus)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_addr)];
const _: [(); 26] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_profile)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, data_type)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, data_size)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, data_offset)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, data_crc)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, dev_profile_str)];
const _: [(); 76] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, chip_id)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_cfg_dde_v_1_0_0_0, reserve)];

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_cfg_hdr {
    pub a_id: u32, // offset=0
    pub a_project: [u8; 24], // offset=4
    pub a_custom: [u8; 16], // offset=28
    pub a_version: [u8; 4], // offset=44
    pub a_author_id: u32, // offset=48
    pub a_ddt_size: u32, // offset=52
    pub a_ddt_num: u32, // offset=56
    pub a_hdr_offset: u32, // offset=60
    pub a_hdr_version: u32, // offset=64
    pub reserve: [u32; 3], // offset=68
}
unsafe impl Sync for aw_cfg_hdr {}
const _: [(); 80] = [(); core::mem::size_of::<aw_cfg_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_cfg_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_cfg_hdr, a_id)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_cfg_hdr, a_project)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_cfg_hdr, a_custom)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_cfg_hdr, a_version)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_cfg_hdr, a_author_id)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_cfg_hdr, a_ddt_size)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_cfg_hdr, a_ddt_num)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_cfg_hdr, a_hdr_offset)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_cfg_hdr, a_hdr_version)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_cfg_hdr, reserve)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_componet_codec_ops {
    pub kcontrol_codec: Option<unsafe extern "C" fn(*mut snd_kcontrol) -> *mut snd_soc_component>, // offset=0
    pub codec_get_drvdata: Option<unsafe extern "C" fn(*mut snd_soc_component) -> *mut core::ffi::c_void>, // offset=8
    pub add_codec_controls: Option<unsafe extern "C" fn(*mut snd_soc_component, *const snd_kcontrol_new, u32) -> i32>, // offset=16
    pub unregister_codec: Option<unsafe extern "C" fn(*mut device)>, // offset=24
    pub register_codec: Option<unsafe extern "C" fn(*mut device, *const snd_soc_component_driver, *mut snd_soc_dai_driver, i32) -> i32>, // offset=32
}
unsafe impl Sync for aw_componet_codec_ops {}
const _: [(); 40] = [(); core::mem::size_of::<aw_componet_codec_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_componet_codec_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_componet_codec_ops, kcontrol_codec)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_componet_codec_ops, codec_get_drvdata)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_componet_codec_ops, add_codec_controls)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_componet_codec_ops, unregister_codec)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_componet_codec_ops, register_codec)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_container {
    pub len: u32, // offset=0
    pub data: [u8; 0], // offset=4
}
unsafe impl Sync for aw_container {}
const _: [(); 4] = [(); core::mem::size_of::<aw_container>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_container>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_container, len)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_container, data)];

// module-local | clang sizeof=1168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_device {
    pub status: i32, // offset=0
    pub chip_id: u32, // offset=4
    pub monitor_start: u32, // offset=8
    pub frcset_en: i32, // offset=12
    pub bop_en: i32, // offset=16
    pub efuse_check: i32, // offset=20
    pub fade_en: i32, // offset=24
    pub reg_num: i32, // offset=28
    pub mute_st: u32, // offset=32
    pub amppd_st: u32, // offset=36
    pub dither_st: u32, // offset=40
    pub txen_st: u32, // offset=44
    pub cur_prof: u8, // offset=48
    pub set_prof: u8, // offset=49
    _pad_0: [u8; 2],
    pub channel: u32, // offset=52
    pub vol_step: u32, // offset=56
    pub re_max: u32, // offset=60
    pub re_min: u32, // offset=64
    pub voltage_offset_debug: i32, // offset=68
    pub voltage_offset: i32, // offset=72
    pub pll_check_disable: bool, // offset=76
    _pad_1: [u8; 3],
    pub dev: *mut device, // offset=80
    pub i2c: *mut i2c_client, // offset=88
    pub monitor_name: [u8; 50], // offset=96
    _pad_2: [u8; 6],
    pub work_queue: *mut workqueue_struct, // offset=152
    pub ef_desc: aw_ef_desc, // offset=160
    pub efcheck_desc: aw_efcheck_desc, // offset=188
    pub profctrl_desc: aw_profctrl_desc, // offset=204
    pub bstctrl_desc: aw_bstctrl_desc, // offset=220
    pub int_desc: aw_int_desc, // offset=240
    pub work_mode: aw_work_mode, // offset=256
    pub pwd_desc: aw_switch_desc, // offset=272
    pub amppd_desc: aw_switch_desc, // offset=296
    pub mute_desc: aw_switch_desc, // offset=320
    pub uls_hmute_desc: aw_switch_desc, // offset=344
    pub txen_desc: aw_txen_desc, // offset=368
    pub vcalb_desc: aw_vcalb_desc, // offset=388
    pub sysst_desc: aw_sysst_desc, // offset=472
    pub cco_mux_desc: aw_cco_mux_desc, // offset=492
    pub voltage_desc: aw_voltage_desc, // offset=508
    pub temp_desc: aw_temperature_desc, // offset=520
    pub ipeak_desc: aw_ipeak_desc, // offset=532
    pub volume_desc: aw_volume_desc, // offset=540
    pub prof_info: aw_prof_info, // offset=568
    pub cali_desc: aw_cali_desc, // offset=592
    _pad_3: [u8; 4],
    pub monitor_desc: aw_monitor_desc, // offset=616
    pub soft_rst: aw_soft_rst, // offset=856
    pub spin_desc: aw_spin_desc, // offset=864
    _pad_4: [u8; 4],
    pub bop_desc: aw_switch_desc, // offset=896
    pub dither_desc: aw_switch_desc, // offset=920
    pub noise_gate_desc: aw_switch_desc, // offset=944
    pub psm_desc: aw_switch_desc, // offset=968
    pub mpd_desc: aw_switch_desc, // offset=992
    pub dsmzth_desc: aw_switch_desc, // offset=1016
    pub auth_desc: aw_auth_desc, // offset=1040
    pub ops: aw_device_ops, // offset=1064
    pub list_node: list_head, // offset=1152
}
unsafe impl Sync for aw_device {}
const _: [(); 1168] = [(); core::mem::size_of::<aw_device>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_device, status)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_device, chip_id)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_device, monitor_start)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_device, frcset_en)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_device, bop_en)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_device, efuse_check)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_device, fade_en)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_device, reg_num)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_device, mute_st)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_device, amppd_st)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_device, dither_st)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_device, txen_st)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_device, cur_prof)];
const _: [(); 49] = [(); core::mem::offset_of!(aw_device, set_prof)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_device, channel)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_device, vol_step)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_device, re_max)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_device, re_min)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_device, voltage_offset_debug)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_device, voltage_offset)];
const _: [(); 76] = [(); core::mem::offset_of!(aw_device, pll_check_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_device, dev)];
const _: [(); 88] = [(); core::mem::offset_of!(aw_device, i2c)];
const _: [(); 96] = [(); core::mem::offset_of!(aw_device, monitor_name)];
const _: [(); 152] = [(); core::mem::offset_of!(aw_device, work_queue)];
const _: [(); 160] = [(); core::mem::offset_of!(aw_device, ef_desc)];
const _: [(); 188] = [(); core::mem::offset_of!(aw_device, efcheck_desc)];
const _: [(); 204] = [(); core::mem::offset_of!(aw_device, profctrl_desc)];
const _: [(); 220] = [(); core::mem::offset_of!(aw_device, bstctrl_desc)];
const _: [(); 240] = [(); core::mem::offset_of!(aw_device, int_desc)];
const _: [(); 256] = [(); core::mem::offset_of!(aw_device, work_mode)];
const _: [(); 272] = [(); core::mem::offset_of!(aw_device, pwd_desc)];
const _: [(); 296] = [(); core::mem::offset_of!(aw_device, amppd_desc)];
const _: [(); 320] = [(); core::mem::offset_of!(aw_device, mute_desc)];
const _: [(); 344] = [(); core::mem::offset_of!(aw_device, uls_hmute_desc)];
const _: [(); 368] = [(); core::mem::offset_of!(aw_device, txen_desc)];
const _: [(); 388] = [(); core::mem::offset_of!(aw_device, vcalb_desc)];
const _: [(); 472] = [(); core::mem::offset_of!(aw_device, sysst_desc)];
const _: [(); 492] = [(); core::mem::offset_of!(aw_device, cco_mux_desc)];
const _: [(); 508] = [(); core::mem::offset_of!(aw_device, voltage_desc)];
const _: [(); 520] = [(); core::mem::offset_of!(aw_device, temp_desc)];
const _: [(); 532] = [(); core::mem::offset_of!(aw_device, ipeak_desc)];
const _: [(); 540] = [(); core::mem::offset_of!(aw_device, volume_desc)];
const _: [(); 568] = [(); core::mem::offset_of!(aw_device, prof_info)];
const _: [(); 592] = [(); core::mem::offset_of!(aw_device, cali_desc)];
const _: [(); 616] = [(); core::mem::offset_of!(aw_device, monitor_desc)];
const _: [(); 856] = [(); core::mem::offset_of!(aw_device, soft_rst)];
const _: [(); 864] = [(); core::mem::offset_of!(aw_device, spin_desc)];
const _: [(); 896] = [(); core::mem::offset_of!(aw_device, bop_desc)];
const _: [(); 920] = [(); core::mem::offset_of!(aw_device, dither_desc)];
const _: [(); 944] = [(); core::mem::offset_of!(aw_device, noise_gate_desc)];
const _: [(); 968] = [(); core::mem::offset_of!(aw_device, psm_desc)];
const _: [(); 992] = [(); core::mem::offset_of!(aw_device, mpd_desc)];
const _: [(); 1016] = [(); core::mem::offset_of!(aw_device, dsmzth_desc)];
const _: [(); 1040] = [(); core::mem::offset_of!(aw_device, auth_desc)];
const _: [(); 1064] = [(); core::mem::offset_of!(aw_device, ops)];
const _: [(); 1152] = [(); core::mem::offset_of!(aw_device, list_node)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_device_ops {
    pub aw_get_version: Option<unsafe extern "C" fn(*mut u8, i32) -> i32>, // offset=0
    pub aw_get_dev_num: Option<unsafe extern "C" fn() -> i32>, // offset=8
    pub aw_i2c_write: Option<unsafe extern "C" fn(*mut i2c_client, u8, u32) -> i32>, // offset=16
    pub aw_i2c_read: Option<unsafe extern "C" fn(*mut i2c_client, u8, *mut u32) -> i32>, // offset=24
    pub aw_i2c_write_bits: Option<unsafe extern "C" fn(*mut i2c_client, u8, u32, u32) -> i32>, // offset=32
    pub aw_reg_val_to_db: Option<unsafe extern "C" fn(u32) -> u32>, // offset=40
    pub aw_db_val_to_reg: Option<unsafe extern "C" fn(u32) -> u32>, // offset=48
    pub aw_get_irq_type: Option<unsafe extern "C" fn(*mut aw_device, u32) -> u32>, // offset=56
    pub aw_reg_force_set: Option<unsafe extern "C" fn(*mut aw_device)>, // offset=64
    pub aw_frcset_check: Option<unsafe extern "C" fn(*mut aw_device) -> i32>, // offset=72
    pub aw_get_voltage_offset: Option<unsafe extern "C" fn(*mut aw_device, *mut i32) -> i32>, // offset=80
}
unsafe impl Sync for aw_device_ops {}
const _: [(); 88] = [(); core::mem::size_of::<aw_device_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_device_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_device_ops, aw_get_version)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_device_ops, aw_get_dev_num)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_device_ops, aw_i2c_write)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_device_ops, aw_i2c_read)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_device_ops, aw_i2c_write_bits)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_device_ops, aw_reg_val_to_db)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_device_ops, aw_db_val_to_reg)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_device_ops, aw_get_irq_type)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_device_ops, aw_reg_force_set)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_device_ops, aw_frcset_check)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_device_ops, aw_get_voltage_offset)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_ef_desc {
    pub count: u32, // offset=0
    pub sequence: [aw_ef_unit; 2], // offset=4
}
unsafe impl Sync for aw_ef_desc {}
const _: [(); 28] = [(); core::mem::size_of::<aw_ef_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_ef_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_ef_desc, count)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_ef_desc, sequence)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_ef_unit {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub check_val: u32, // offset=8
}
unsafe impl Sync for aw_ef_unit {}
const _: [(); 12] = [(); core::mem::size_of::<aw_ef_unit>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_ef_unit>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_ef_unit, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_ef_unit, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_ef_unit, check_val)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_efcheck_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub and_val: u32, // offset=8
    pub or_val: u32, // offset=12
}
unsafe impl Sync for aw_efcheck_desc {}
const _: [(); 16] = [(); core::mem::size_of::<aw_efcheck_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_efcheck_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_efcheck_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_efcheck_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_efcheck_desc, and_val)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_efcheck_desc, or_val)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_int_desc {
    pub mask_reg: u32, // offset=0
    pub st_reg: u32, // offset=4
    pub mask_default: u32, // offset=8
    pub int_mask: u32, // offset=12
}
unsafe impl Sync for aw_int_desc {}
const _: [(); 16] = [(); core::mem::size_of::<aw_int_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_int_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_int_desc, mask_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_int_desc, st_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_int_desc, mask_default)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_int_desc, int_mask)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_ioctl_msg_t {
    pub r#type: i32, // offset=0
    pub opcode_id: i32, // offset=4
    pub version: i32, // offset=8
    pub data_len: i32, // offset=12
    pub data_buf: *mut u8, // offset=16
    pub reseriver: [i32; 2], // offset=24
}
unsafe impl Sync for aw_ioctl_msg_t {}
const _: [(); 32] = [(); core::mem::size_of::<aw_ioctl_msg_t>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_ioctl_msg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_ioctl_msg_t, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_ioctl_msg_t, opcode_id)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_ioctl_msg_t, version)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_ioctl_msg_t, data_len)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_ioctl_msg_t, data_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_ioctl_msg_t, reseriver)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_ipeak_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
}
unsafe impl Sync for aw_ipeak_desc {}
const _: [(); 8] = [(); core::mem::size_of::<aw_ipeak_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_ipeak_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_ipeak_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_ipeak_desc, mask)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_cfg {
    pub monitor_status: u8, // offset=0
    _pad_0: [u8; 3],
    pub monitor_switch: u32, // offset=4
    pub monitor_time: u32, // offset=8
    pub monitor_count: u32, // offset=12
    pub logic_switch: u32, // offset=16
    pub temp_switch: u32, // offset=20
    pub temp_aplha: u32, // offset=24
    pub vol_switch: u32, // offset=28
    pub vol_aplha: u32, // offset=32
    pub ipeak_switch: u32, // offset=36
    pub gain_switch: u32, // offset=40
    pub vmax_switch: u32, // offset=44
    pub temp_source: u32, // offset=48
    pub vol_source: u32, // offset=52
    pub vol_mode: u32, // offset=56
    _pad_1: [u8; 4],
    pub temp_info: aw_table_info, // offset=64
    pub vol_info: aw_table_info, // offset=80
}
unsafe impl Sync for aw_monitor_cfg {}
const _: [(); 96] = [(); core::mem::size_of::<aw_monitor_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_monitor_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_cfg, monitor_status)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_monitor_cfg, monitor_switch)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_monitor_cfg, monitor_time)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_monitor_cfg, monitor_count)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_monitor_cfg, logic_switch)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_monitor_cfg, temp_switch)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_monitor_cfg, temp_aplha)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_monitor_cfg, vol_switch)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_monitor_cfg, vol_aplha)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_monitor_cfg, ipeak_switch)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_monitor_cfg, gain_switch)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_monitor_cfg, vmax_switch)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_monitor_cfg, temp_source)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_monitor_cfg, vol_source)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_monitor_cfg, vol_mode)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_monitor_cfg, temp_info)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_monitor_cfg, vol_info)];

// module-local | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_desc {
    pub delay_work: delayed_work, // offset=0
    pub monitor_cfg: aw_monitor_cfg, // offset=88
    pub mon_start_flag: bool, // offset=184
    pub first_entry: u8, // offset=185
    pub samp_count: u8, // offset=186
    pub db_offset: u8, // offset=187
    pub monitor_mode: u8, // offset=188
    _pad_0: [u8; 3],
    pub pre_vmax: u32, // offset=192
    pub temp_trace: aw_monitor_trace, // offset=196
    pub vol_trace: aw_monitor_trace, // offset=216
    _pad_1: [u8; 4],
}
unsafe impl Sync for aw_monitor_desc {}
const _: [(); 240] = [(); core::mem::size_of::<aw_monitor_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_monitor_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_desc, delay_work)];
const _: [(); 88] = [(); core::mem::offset_of!(aw_monitor_desc, monitor_cfg)];
const _: [(); 184] = [(); core::mem::offset_of!(aw_monitor_desc, mon_start_flag)];
const _: [(); 185] = [(); core::mem::offset_of!(aw_monitor_desc, first_entry)];
const _: [(); 186] = [(); core::mem::offset_of!(aw_monitor_desc, samp_count)];
const _: [(); 187] = [(); core::mem::offset_of!(aw_monitor_desc, db_offset)];
const _: [(); 188] = [(); core::mem::offset_of!(aw_monitor_desc, monitor_mode)];
const _: [(); 192] = [(); core::mem::offset_of!(aw_monitor_desc, pre_vmax)];
const _: [(); 196] = [(); core::mem::offset_of!(aw_monitor_desc, temp_trace)];
const _: [(); 216] = [(); core::mem::offset_of!(aw_monitor_desc, vol_trace)];

// module-local | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_hdr {
    pub check_sum: u32, // offset=0
    pub monitor_ver: u32, // offset=4
    pub chip_type: [u8; 8], // offset=8
    pub ui_ver: u32, // offset=16
    pub monitor_switch: u32, // offset=20
    pub monitor_time: u32, // offset=24
    pub monitor_count: u32, // offset=28
    pub ipeak_switch: u32, // offset=32
    pub gain_switch: u32, // offset=36
    pub vmax_switch: u32, // offset=40
    pub temp_switch: u32, // offset=44
    pub temp_aplha: u32, // offset=48
    pub temp_num: u32, // offset=52
    pub single_temp_size: u32, // offset=56
    pub temp_offset: u32, // offset=60
    pub vol_switch: u32, // offset=64
    pub vol_aplha: u32, // offset=68
    pub vol_num: u32, // offset=72
    pub single_vol_size: u32, // offset=76
    pub vol_offset: u32, // offset=80
}
unsafe impl Sync for aw_monitor_hdr {}
const _: [(); 84] = [(); core::mem::size_of::<aw_monitor_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_monitor_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_hdr, check_sum)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_monitor_hdr, monitor_ver)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_monitor_hdr, chip_type)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_monitor_hdr, ui_ver)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_monitor_hdr, monitor_switch)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_monitor_hdr, monitor_time)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_monitor_hdr, monitor_count)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_monitor_hdr, ipeak_switch)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_monitor_hdr, gain_switch)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_monitor_hdr, vmax_switch)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_monitor_hdr, temp_switch)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_monitor_hdr, temp_aplha)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_monitor_hdr, temp_num)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_monitor_hdr, single_temp_size)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_monitor_hdr, temp_offset)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_monitor_hdr, vol_switch)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_monitor_hdr, vol_aplha)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_monitor_hdr, vol_num)];
const _: [(); 76] = [(); core::mem::offset_of!(aw_monitor_hdr, single_vol_size)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_monitor_hdr, vol_offset)];

// module-local | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_hdr_v_0_1_1 {
    pub check_sum: u32, // offset=0
    pub monitor_ver: u32, // offset=4
    pub chip_type: [u8; 16], // offset=8
    pub ui_ver: u32, // offset=24
    pub monitor_time: u32, // offset=28
    pub monitor_count: u32, // offset=32
    pub enable_flag: u32, // offset=36
    pub temp_aplha: u32, // offset=40
    pub temp_num: u32, // offset=44
    pub single_temp_size: u32, // offset=48
    pub temp_offset: u32, // offset=52
    pub vol_aplha: u32, // offset=56
    pub vol_num: u32, // offset=60
    pub single_vol_size: u32, // offset=64
    pub vol_offset: u32, // offset=68
    pub reserver: [u32; 3], // offset=72
}
unsafe impl Sync for aw_monitor_hdr_v_0_1_1 {}
const _: [(); 84] = [(); core::mem::size_of::<aw_monitor_hdr_v_0_1_1>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_monitor_hdr_v_0_1_1>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, check_sum)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, monitor_ver)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, chip_type)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, ui_ver)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, monitor_time)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, monitor_count)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, enable_flag)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, temp_aplha)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, temp_num)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, single_temp_size)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, temp_offset)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, vol_aplha)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, vol_num)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, single_vol_size)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, vol_offset)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_1, reserver)];

// module-local | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_hdr_v_0_1_2 {
    pub check_sum: u32, // offset=0
    pub monitor_ver: u32, // offset=4
    pub chip_type: [u8; 16], // offset=8
    pub ui_ver: u32, // offset=24
    pub monitor_time: u32, // offset=28
    pub monitor_count: u32, // offset=32
    pub enable_flag: u32, // offset=36
    pub temp_aplha: u32, // offset=40
    pub temp_num: u32, // offset=44
    pub single_temp_size: u32, // offset=48
    pub temp_offset: u32, // offset=52
    pub vol_aplha: u32, // offset=56
    pub vol_num: u32, // offset=60
    pub single_vol_size: u32, // offset=64
    pub vol_offset: u32, // offset=68
    pub reserver: [u32; 3], // offset=72
}
unsafe impl Sync for aw_monitor_hdr_v_0_1_2 {}
const _: [(); 84] = [(); core::mem::size_of::<aw_monitor_hdr_v_0_1_2>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_monitor_hdr_v_0_1_2>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, check_sum)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, monitor_ver)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, chip_type)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, ui_ver)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, monitor_time)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, monitor_count)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, enable_flag)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, temp_aplha)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, temp_num)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, single_temp_size)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, temp_offset)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, vol_aplha)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, vol_num)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, single_vol_size)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, vol_offset)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_monitor_hdr_v_0_1_2, reserver)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_monitor_trace {
    pub pre_val: i32, // offset=0
    pub sum_val: i32, // offset=4
    pub aw_table: aw_table, // offset=8
}
unsafe impl Sync for aw_monitor_trace {}
const _: [(); 20] = [(); core::mem::size_of::<aw_monitor_trace>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_monitor_trace>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_monitor_trace, pre_val)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_monitor_trace, sum_val)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_monitor_trace, aw_table)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_msg_hdr {
    pub r#type: i32, // offset=0
    pub opcode_id: i32, // offset=4
    pub version: i32, // offset=8
    pub reseriver: [i32; 3], // offset=12
}
unsafe impl Sync for aw_msg_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<aw_msg_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_msg_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_msg_hdr, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_msg_hdr, opcode_id)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_msg_hdr, version)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_msg_hdr, reseriver)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_msg_hdr_v_1_0_0_0 {
    pub checksum: i32, // offset=0
    pub version: i32, // offset=4
    pub r#type: i32, // offset=8
    pub params_id: i32, // offset=12
    pub channel: i32, // offset=16
    pub num: i32, // offset=20
    pub data_size: i32, // offset=24
    pub reseriver: [i32; 3], // offset=28
}
unsafe impl Sync for aw_msg_hdr_v_1_0_0_0 {}
const _: [(); 40] = [(); core::mem::size_of::<aw_msg_hdr_v_1_0_0_0>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_msg_hdr_v_1_0_0_0>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, checksum)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, version)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, params_id)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, channel)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, num)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, data_size)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_msg_hdr_v_1_0_0_0, reseriver)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_prof_desc {
    pub prof_st: u32, // offset=0
    pub id: u32, // offset=4
    pub prf_str: *mut u8, // offset=8
    pub sec_desc: [aw_sec_data_desc; 2], // offset=16
}
unsafe impl Sync for aw_prof_desc {}
const _: [(); 48] = [(); core::mem::size_of::<aw_prof_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_prof_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_prof_desc, prof_st)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_prof_desc, id)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_prof_desc, prf_str)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_prof_desc, sec_desc)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_prof_info {
    pub count: u32, // offset=0
    _pad_0: [u8; 4],
    pub prof_name_list: *mut *mut u8, // offset=8
    pub prof_desc: *mut aw_prof_desc, // offset=16
}
unsafe impl Sync for aw_prof_info {}
const _: [(); 24] = [(); core::mem::size_of::<aw_prof_info>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_prof_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_prof_info, count)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_prof_info, prof_name_list)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_prof_info, prof_desc)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_profctrl_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub spk_mode: u32, // offset=8
    pub cfg_mode: u32, // offset=12
}
unsafe impl Sync for aw_profctrl_desc {}
const _: [(); 16] = [(); core::mem::size_of::<aw_profctrl_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_profctrl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_profctrl_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_profctrl_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_profctrl_desc, spk_mode)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_profctrl_desc, cfg_mode)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_reg_ch {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub left_val: u32, // offset=8
    pub right_val: u32, // offset=12
}
unsafe impl Sync for aw_reg_ch {}
const _: [(); 16] = [(); core::mem::size_of::<aw_reg_ch>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_reg_ch>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_reg_ch, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_reg_ch, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_reg_ch, left_val)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_reg_ch, right_val)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_sec_data_desc {
    pub len: u32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut u8, // offset=8
}
unsafe impl Sync for aw_sec_data_desc {}
const _: [(); 16] = [(); core::mem::size_of::<aw_sec_data_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_sec_data_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_sec_data_desc, len)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_sec_data_desc, data)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_soft_rst {
    pub reg: i32, // offset=0
    pub reg_value: i32, // offset=4
}
unsafe impl Sync for aw_soft_rst {}
const _: [(); 8] = [(); core::mem::size_of::<aw_soft_rst>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_soft_rst>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_soft_rst, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_soft_rst, reg_value)];

// module-local | clang sizeof=2 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_spin_ch {
    pub rx_val: u16, // offset=0
}
unsafe impl Sync for aw_spin_ch {}
const _: [(); 2] = [(); core::mem::size_of::<aw_spin_ch>()];
const _: [(); 2] = [(); core::mem::align_of::<aw_spin_ch>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_spin_ch, rx_val)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_spin_desc {
    pub aw_spin_kcontrol_st: i32, // offset=0
    pub spin_table: [aw_spin_ch; 4], // offset=4
    pub rx_desc: aw_reg_ch, // offset=12
}
unsafe impl Sync for aw_spin_desc {}
const _: [(); 28] = [(); core::mem::size_of::<aw_spin_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_spin_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_spin_desc, aw_spin_kcontrol_st)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_spin_desc, spin_table)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_spin_desc, rx_desc)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_switch_desc {
    pub name: *mut u8, // offset=0
    pub reg: u32, // offset=8
    pub mask: u32, // offset=12
    pub enable: u32, // offset=16
    pub disable: u32, // offset=20
}
unsafe impl Sync for aw_switch_desc {}
const _: [(); 24] = [(); core::mem::size_of::<aw_switch_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_switch_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_switch_desc, name)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_switch_desc, reg)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_switch_desc, mask)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_switch_desc, enable)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_switch_desc, disable)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_sysst_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub st_check: u32, // offset=8
    pub st_sws_check: u32, // offset=12
    pub pll_check: u32, // offset=16
}
unsafe impl Sync for aw_sysst_desc {}
const _: [(); 20] = [(); core::mem::size_of::<aw_sysst_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_sysst_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_sysst_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_sysst_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_sysst_desc, st_check)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_sysst_desc, st_sws_check)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_sysst_desc, pll_check)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_table {
    pub min_val: i16, // offset=0
    pub max_val: i16, // offset=2
    pub ipeak: u16, // offset=4
    pub gain: u16, // offset=6
    pub vmax: u32, // offset=8
}
unsafe impl Sync for aw_table {}
const _: [(); 12] = [(); core::mem::size_of::<aw_table>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_table, min_val)];
const _: [(); 2] = [(); core::mem::offset_of!(aw_table, max_val)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_table, ipeak)];
const _: [(); 6] = [(); core::mem::offset_of!(aw_table, gain)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_table, vmax)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_table_info {
    pub table_num: u8, // offset=0
    _pad_0: [u8; 7],
    pub aw_table: *mut aw_table, // offset=8
}
unsafe impl Sync for aw_table_info {}
const _: [(); 16] = [(); core::mem::size_of::<aw_table_info>()];
const _: [(); 8] = [(); core::mem::align_of::<aw_table_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_table_info, table_num)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_table_info, aw_table)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_temperature_desc {
    pub reg: u32, // offset=0
    pub sign_mask: u32, // offset=4
    pub neg_mask: u32, // offset=8
}
unsafe impl Sync for aw_temperature_desc {}
const _: [(); 12] = [(); core::mem::size_of::<aw_temperature_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_temperature_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_temperature_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_temperature_desc, sign_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_temperature_desc, neg_mask)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_txen_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub enable: u32, // offset=8
    pub disable: u32, // offset=12
    pub cfg_val: u32, // offset=16
}
unsafe impl Sync for aw_txen_desc {}
const _: [(); 20] = [(); core::mem::size_of::<aw_txen_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_txen_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_txen_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_txen_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_txen_desc, enable)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_txen_desc, disable)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_txen_desc, cfg_val)];

// module-local | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_vcalb_desc {
    pub icalk_reg: u32, // offset=0
    pub icalk_reg_mask: u32, // offset=4
    pub icalk_shift: u32, // offset=8
    pub icalkl_reg: u32, // offset=12
    pub icalkl_reg_mask: u32, // offset=16
    pub icalkl_shift: u32, // offset=20
    pub icalk_sign_mask: u32, // offset=24
    pub icalk_neg_mask: u32, // offset=28
    pub icalk_value_factor: i32, // offset=32
    pub vcalk_reg: u32, // offset=36
    pub vcalk_reg_mask: u32, // offset=40
    pub vcalk_shift: u32, // offset=44
    pub vcalkl_reg: u32, // offset=48
    pub vcalkl_reg_mask: u32, // offset=52
    pub vcalkl_shift: u32, // offset=56
    pub vcalk_sign_mask: u32, // offset=60
    pub vcalk_neg_mask: u32, // offset=64
    pub vcalk_value_factor: i32, // offset=68
    pub vcalb_reg: u32, // offset=72
    pub cabl_base_value: i32, // offset=76
    pub vcal_factor: i32, // offset=80
}
unsafe impl Sync for aw_vcalb_desc {}
const _: [(); 84] = [(); core::mem::size_of::<aw_vcalb_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_vcalb_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_reg_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_shift)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_vcalb_desc, icalkl_reg)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_vcalb_desc, icalkl_reg_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_vcalb_desc, icalkl_shift)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_sign_mask)];
const _: [(); 28] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_neg_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(aw_vcalb_desc, icalk_value_factor)];
const _: [(); 36] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_reg)];
const _: [(); 40] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_reg_mask)];
const _: [(); 44] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_shift)];
const _: [(); 48] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalkl_reg)];
const _: [(); 52] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalkl_reg_mask)];
const _: [(); 56] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalkl_shift)];
const _: [(); 60] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_sign_mask)];
const _: [(); 64] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_neg_mask)];
const _: [(); 68] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalk_value_factor)];
const _: [(); 72] = [(); core::mem::offset_of!(aw_vcalb_desc, vcalb_reg)];
const _: [(); 76] = [(); core::mem::offset_of!(aw_vcalb_desc, cabl_base_value)];
const _: [(); 80] = [(); core::mem::offset_of!(aw_vcalb_desc, vcal_factor)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_voltage_desc {
    pub reg: u32, // offset=0
    pub vbat_range: u32, // offset=4
    pub int_bit: u32, // offset=8
}
unsafe impl Sync for aw_voltage_desc {}
const _: [(); 12] = [(); core::mem::size_of::<aw_voltage_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_voltage_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_voltage_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_voltage_desc, vbat_range)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_voltage_desc, int_bit)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_volume_desc {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub shift: u32, // offset=8
    pub init_volume: i32, // offset=12
    pub mute_volume: i32, // offset=16
    pub ctl_volume: i32, // offset=20
    pub monitor_volume: i32, // offset=24
}
unsafe impl Sync for aw_volume_desc {}
const _: [(); 28] = [(); core::mem::size_of::<aw_volume_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_volume_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_volume_desc, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_volume_desc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_volume_desc, shift)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_volume_desc, init_volume)];
const _: [(); 16] = [(); core::mem::offset_of!(aw_volume_desc, mute_volume)];
const _: [(); 20] = [(); core::mem::offset_of!(aw_volume_desc, ctl_volume)];
const _: [(); 24] = [(); core::mem::offset_of!(aw_volume_desc, monitor_volume)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aw_work_mode {
    pub reg: u32, // offset=0
    pub mask: u32, // offset=4
    pub spk_val: u32, // offset=8
    pub rcv_val: u32, // offset=12
}
unsafe impl Sync for aw_work_mode {}
const _: [(); 16] = [(); core::mem::size_of::<aw_work_mode>()];
const _: [(); 4] = [(); core::mem::align_of::<aw_work_mode>()];
const _: [(); 0] = [(); core::mem::offset_of!(aw_work_mode, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(aw_work_mode, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(aw_work_mode, spk_val)];
const _: [(); 12] = [(); core::mem::offset_of!(aw_work_mode, rcv_val)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bin_container {
    pub len: u32, // offset=0
    pub data: [u8; 0], // offset=4
}
unsafe impl Sync for bin_container {}
const _: [(); 4] = [(); core::mem::size_of::<bin_container>()];
const _: [(); 4] = [(); core::mem::align_of::<bin_container>()];
const _: [(); 0] = [(); core::mem::offset_of!(bin_container, len)];
const _: [(); 4] = [(); core::mem::offset_of!(bin_container, data)];

// module-local | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bin_header_info {
    pub header_len: u32, // offset=0
    pub check_sum: u32, // offset=4
    pub header_ver: u32, // offset=8
    pub bin_data_type: u32, // offset=12
    pub bin_data_ver: u32, // offset=16
    pub bin_data_len: u32, // offset=20
    pub ui_ver: u32, // offset=24
    pub chip_type: [u8; 8], // offset=28
    pub reg_byte_len: u32, // offset=36
    pub data_byte_len: u32, // offset=40
    pub device_addr: u32, // offset=44
    pub valid_data_len: u32, // offset=48
    pub valid_data_addr: u32, // offset=52
    pub reg_num: u32, // offset=56
    pub reg_data_byte_len: u32, // offset=60
    pub download_addr: u32, // offset=64
    pub app_version: u32, // offset=68
}
unsafe impl Sync for bin_header_info {}
const _: [(); 72] = [(); core::mem::size_of::<bin_header_info>()];
const _: [(); 4] = [(); core::mem::align_of::<bin_header_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(bin_header_info, header_len)];
const _: [(); 4] = [(); core::mem::offset_of!(bin_header_info, check_sum)];
const _: [(); 8] = [(); core::mem::offset_of!(bin_header_info, header_ver)];
const _: [(); 12] = [(); core::mem::offset_of!(bin_header_info, bin_data_type)];
const _: [(); 16] = [(); core::mem::offset_of!(bin_header_info, bin_data_ver)];
const _: [(); 20] = [(); core::mem::offset_of!(bin_header_info, bin_data_len)];
const _: [(); 24] = [(); core::mem::offset_of!(bin_header_info, ui_ver)];
const _: [(); 28] = [(); core::mem::offset_of!(bin_header_info, chip_type)];
const _: [(); 36] = [(); core::mem::offset_of!(bin_header_info, reg_byte_len)];
const _: [(); 40] = [(); core::mem::offset_of!(bin_header_info, data_byte_len)];
const _: [(); 44] = [(); core::mem::offset_of!(bin_header_info, device_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(bin_header_info, valid_data_len)];
const _: [(); 52] = [(); core::mem::offset_of!(bin_header_info, valid_data_addr)];
const _: [(); 56] = [(); core::mem::offset_of!(bin_header_info, reg_num)];
const _: [(); 60] = [(); core::mem::offset_of!(bin_header_info, reg_data_byte_len)];
const _: [(); 64] = [(); core::mem::offset_of!(bin_header_info, download_addr)];
const _: [(); 68] = [(); core::mem::offset_of!(bin_header_info, app_version)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct class {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 88],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];
const _: [(); 0] = [(); core::mem::offset_of!(class, name)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct class_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*const class, *const class_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*const class, *const class_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for class_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<class_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<class_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(class_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(class_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(class_attribute, store)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    _pad_0: [u8; 648],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(device_attribute, store)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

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

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 40],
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
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware {
    pub size: u64, // offset=0
    pub data: *const u8, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware, size)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware, data)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 944],
    pub nr: i32, // offset=944
    _pad_1: [u8; 180],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];
const _: [(); 944] = [(); core::mem::offset_of!(i2c_adapter, nr)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 2],
    pub addr: u16, // offset=2
    _pad_1: [u8; 20],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_device_id {
    pub name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub driver_data: u64, // offset=24
}
unsafe impl Sync for i2c_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<i2c_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_device_id, name)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_device_id, driver_data)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_driver {
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut i2c_client) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut i2c_client)>, // offset=16
    pub shutdown: Option<unsafe extern "C" fn(*mut i2c_client)>, // offset=24
    _pad_1: [u8; 16],
    pub driver: device_driver, // offset=48
    pub id_table: *const i2c_device_id, // offset=200
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_driver {}
const _: [(); 248] = [(); core::mem::size_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_driver, shutdown)];
const _: [(); 48] = [(); core::mem::offset_of!(i2c_driver, driver)];
const _: [(); 200] = [(); core::mem::offset_of!(i2c_driver, id_table)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_msg {
    pub addr: u16, // offset=0
    pub flags: u16, // offset=2
    pub len: u16, // offset=4
    _pad_0: [u8; 2],
    pub buf: *mut u8, // offset=8
}
unsafe impl Sync for i2c_msg {}
const _: [(); 16] = [(); core::mem::size_of::<i2c_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_msg, addr)];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_msg, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_msg, len)];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_msg, buf)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobject {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobject, name)];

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

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct miscdevice {
    pub minor: i32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub fops: *const file_operations, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for miscdevice {}
const _: [(); 80] = [(); core::mem::size_of::<miscdevice>()];
const _: [(); 8] = [(); core::mem::align_of::<miscdevice>()];
const _: [(); 0] = [(); core::mem::offset_of!(miscdevice, minor)];
const _: [(); 8] = [(); core::mem::offset_of!(miscdevice, name)];
const _: [(); 16] = [(); core::mem::offset_of!(miscdevice, fops)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct misight_mievent {
    _pad_0: [u8; 24],
}
unsafe impl Sync for misight_mievent {}
const _: [(); 24] = [(); core::mem::size_of::<misight_mievent>()];
const _: [(); 8] = [(); core::mem::align_of::<misight_mievent>()];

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

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// kernel-abi | clang sizeof=1160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct power_supply {
    _pad_0: [u8; 1160],
}
unsafe impl Sync for power_supply {}
const _: [(); 1160] = [(); core::mem::size_of::<power_supply>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union power_supply_propval {
    pub intval: i32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for power_supply_propval {}
const _: [(); 8] = [(); core::mem::size_of::<power_supply_propval>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply_propval>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ptr_params_data {
    pub len: i32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut i32, // offset=8
}
unsafe impl Sync for ptr_params_data {}
const _: [(); 16] = [(); core::mem::size_of::<ptr_params_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ptr_params_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ptr_params_data, len)];
const _: [(); 8] = [(); core::mem::offset_of!(ptr_params_data, data)];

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

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_info {
    _pad_0: [u8; 64],
    pub r#type: i32, // offset=64
    _pad_1: [u8; 4],
    pub count: u32, // offset=72
    _pad_2: [u8; 4],
    pub value: __anon_rec_6ca22be85c58, // offset=80
    _pad_3: [u8; 64],
}
unsafe impl Sync for snd_ctl_elem_info {}
const _: [(); 272] = [(); core::mem::size_of::<snd_ctl_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_info>()];
const _: [(); 64] = [(); core::mem::offset_of!(snd_ctl_elem_info, r#type)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_info, count)];
const _: [(); 80] = [(); core::mem::offset_of!(snd_ctl_elem_info, value)];

// kernel-abi | clang sizeof=1224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_value {
    _pad_0: [u8; 72],
    pub value: __anon_rec_22061f50012e, // offset=72
    _pad_1: [u8; 128],
}
unsafe impl Sync for snd_ctl_elem_value {}
const _: [(); 1224] = [(); core::mem::size_of::<snd_ctl_elem_value>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_value>()];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_value, value)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol {
    _pad_0: [u8; 120],
    pub private_value: u64, // offset=120
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 120] = [(); core::mem::offset_of!(snd_kcontrol, private_value)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_kcontrol, private_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    pub iface: i32, // offset=0
    _pad_0: [u8; 12],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 4],
    pub access: u32, // offset=28
    _pad_2: [u8; 8],
    pub info: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_info) -> i32>, // offset=40
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    pub tlv: __anon_rec_ef5477240c90, // offset=64
    pub private_value: u64, // offset=72
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_kcontrol_new, iface)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_kcontrol_new, access)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_kcontrol_new, info)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_kcontrol_new, tlv)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_hw_params {
    _pad_0: [u8; 608],
}
unsafe impl Sync for snd_pcm_hw_params {}
const _: [(); 608] = [(); core::mem::size_of::<snd_pcm_hw_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hw_params>()];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_substream {
    _pad_0: [u8; 60],
    pub stream: i32, // offset=60
    _pad_1: [u8; 288],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];
const _: [(); 60] = [(); core::mem::offset_of!(snd_pcm_substream, stream)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    _pad_1: [u8; 232],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    _pad_0: [u8; 56],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_2: [u8; 312],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    _pad_0: [u8; 112],
    pub component: *mut snd_soc_component, // offset=112
    _pad_1: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 76],
    pub ops: *const snd_soc_dai_ops, // offset=88
    _pad_1: [u8; 8],
    pub capture: snd_soc_pcm_stream, // offset=104
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_driver, id)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_driver, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_driver, capture)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_ops {
    _pad_0: [u8; 32],
    pub set_sysclk: Option<unsafe extern "C" fn(*mut snd_soc_dai, i32, u32, i32) -> i32>, // offset=32
    _pad_1: [u8; 24],
    pub set_fmt: Option<unsafe extern "C" fn(*mut snd_soc_dai, u32) -> i32>, // offset=64
    _pad_2: [u8; 64],
    pub mute_stream: Option<unsafe extern "C" fn(*mut snd_soc_dai, i32, i32) -> i32>, // offset=136
    pub startup: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai) -> i32>, // offset=144
    pub shutdown: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai)>, // offset=152
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params, *mut snd_soc_dai) -> i32>, // offset=160
    _pad_3: [u8; 56],
}
unsafe impl Sync for snd_soc_dai_ops {}
const _: [(); 224] = [(); core::mem::size_of::<snd_soc_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_ops>()];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_dai_ops, set_sysclk)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_soc_dai_ops, set_fmt)];
const _: [(); 136] = [(); core::mem::offset_of!(snd_soc_dai_ops, mute_stream)];
const _: [(); 144] = [(); core::mem::offset_of!(snd_soc_dai_ops, startup)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_ops, shutdown)];
const _: [(); 160] = [(); core::mem::offset_of!(snd_soc_dai_ops, hw_params)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_stream {
    pub stream_name: *const u8, // offset=0
    pub formats: u64, // offset=8
    _pad_0: [u8; 4],
    pub rates: u32, // offset=20
    _pad_1: [u8; 8],
    pub channels_min: u32, // offset=32
    pub channels_max: u32, // offset=36
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_pcm_stream {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_pcm_stream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_stream>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_pcm_stream, stream_name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_pcm_stream, formats)];
const _: [(); 20] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rates)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_min)];
const _: [(); 36] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_max)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct soc_enum {
    _pad_0: [u8; 8],
    pub items: u32, // offset=8
    _pad_1: [u8; 4],
    pub texts: *const *const u8, // offset=16
    _pad_2: [u8; 80],
}
unsafe impl Sync for soc_enum {}
const _: [(); 104] = [(); core::mem::size_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::offset_of!(soc_enum, items)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_enum, texts)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct soc_mixer_control {
    pub min: i32, // offset=0
    pub max: i32, // offset=4
    _pad_0: [u8; 4],
    pub reg: i32, // offset=12
    pub rreg: i32, // offset=16
    pub shift: u32, // offset=20
    pub rshift: u32, // offset=24
    _pad_1: [u8; 4],
    pub sign_bit: u32, // offset=32
    _pad_2: [u8; 68],
}
unsafe impl Sync for soc_mixer_control {}
impl soc_mixer_control {
    #[inline(always)]
    pub const unsafe fn __bf_get_autodisable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_autodisable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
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
    pub const unsafe fn __bf_get_invert(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_invert(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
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
const _: [(); 104] = [(); core::mem::size_of::<soc_mixer_control>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_mixer_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_mixer_control, min)];
const _: [(); 4] = [(); core::mem::offset_of!(soc_mixer_control, max)];
const _: [(); 12] = [(); core::mem::offset_of!(soc_mixer_control, reg)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_mixer_control, rreg)];
const _: [(); 20] = [(); core::mem::offset_of!(soc_mixer_control, shift)];
const _: [(); 24] = [(); core::mem::offset_of!(soc_mixer_control, rshift)];
const _: [(); 32] = [(); core::mem::offset_of!(soc_mixer_control, sign_bit)];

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

