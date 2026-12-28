// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum rtc6226_buf_t
pub const RTC6226_FM_BUF_SRCH_LIST: u32 = 0 as u32;
pub const RTC6226_FM_BUF_EVENTS: u32 = 1 as u32;
pub const RTC6226_FM_BUF_RT_RDS: u32 = 2 as u32;
pub const RTC6226_FM_BUF_PS_RDS: u32 = 3 as u32;
pub const RTC6226_FM_BUF_RAW_RDS: u32 = 4 as u32;
pub const RTC6226_FM_BUF_AF_LIST: u32 = 5 as u32;
pub const RTC6226_FM_BUF_RT_PLUS: u32 = 11 as u32;
pub const RTC6226_FM_BUF_ERT: u32 = 12 as u32;
pub const RTC6226_FM_BUF_MAX: u32 = 13 as u32;

// enum rtc6226_ctrl_id
pub const RTC6226_ID_CSR0_ENABLE: u32 = 0 as u32;
pub const RTC6226_ID_CSR0_DISABLE: u32 = 1 as u32;
pub const RTC6226_ID_DEVICEID: u32 = 2 as u32;
pub const RTC6226_ID_CSR0_DIS_SMUTE: u32 = 3 as u32;
pub const RTC6226_ID_CSR0_DIS_MUTE: u32 = 4 as u32;
pub const RTC6226_ID_CSR0_DEEM: u32 = 5 as u32;
pub const RTC6226_ID_CSR0_BLNDADJUST: u32 = 6 as u32;
pub const RTC6226_ID_CSR0_VOLUME: u32 = 7 as u32;
pub const RTC6226_ID_CSR0_BAND: u32 = 8 as u32;
pub const RTC6226_ID_CSR0_CHSPACE: u32 = 9 as u32;
pub const RTC6226_ID_CSR0_DIS_AGC: u32 = 10 as u32;
pub const RTC6226_ID_CSR0_RDS_EN: u32 = 11 as u32;
pub const RTC6226_ID_SEEK_CANCEL: u32 = 12 as u32;
pub const RTC6226_ID_CSR0_SEEKRSSITH: u32 = 13 as u32;
pub const RTC6226_ID_CSR0_OFSTH: u32 = 14 as u32;
pub const RTC6226_ID_CSR0_QLTTH: u32 = 15 as u32;
pub const RTC6226_ID_RSSI: u32 = 16 as u32;
pub const RTC6226_ID_RDS_RDY: u32 = 17 as u32;
pub const RTC6226_ID_STD: u32 = 18 as u32;
pub const RTC6226_ID_SF: u32 = 19 as u32;
pub const RTC6226_ID_RDS_SYNC: u32 = 20 as u32;
pub const RTC6226_ID_SI: u32 = 21 as u32;

// enum rtc6226_evt_t
pub const RTC6226_EVT_RADIO_READY: u32 = 0 as u32;
pub const RTC6226_EVT_TUNE_SUCC: u32 = 1 as u32;
pub const RTC6226_EVT_SEEK_COMPLETE: u32 = 2 as u32;
pub const RTC6226_EVT_SCAN_NEXT: u32 = 3 as u32;
pub const RTC6226_EVT_NEW_RAW_RDS: u32 = 4 as u32;
pub const RTC6226_EVT_NEW_RT_RDS: u32 = 5 as u32;
pub const RTC6226_EVT_NEW_PS_RDS: u32 = 6 as u32;
pub const RTC6226_EVT_ERROR: u32 = 7 as u32;
pub const RTC6226_EVT_BELOW_TH: u32 = 8 as u32;
pub const RTC6226_EVT_ABOVE_TH: u32 = 9 as u32;
pub const RTC6226_EVT_STEREO: u32 = 10 as u32;
pub const RTC6226_EVT_MONO: u32 = 11 as u32;
pub const RTC6226_EVT_RDS_AVAIL: u32 = 12 as u32;
pub const RTC6226_EVT_RDS_NOT_AVAIL: u32 = 13 as u32;
pub const RTC6226_EVT_NEW_SRCH_LIST: u32 = 14 as u32;
pub const RTC6226_EVT_NEW_AF_LIST: u32 = 15 as u32;
pub const RTC6226_EVT_TXRDSDAT: u32 = 16 as u32;
pub const RTC6226_EVT_TXRDSDONE: u32 = 17 as u32;
pub const RTC6226_EVT_RADIO_DISABLED: u32 = 18 as u32;
pub const RTC6226_EVT_NEW_ODA: u32 = 19 as u32;
pub const RTC6226_EVT_NEW_RT_PLUS: u32 = 20 as u32;
pub const RTC6226_EVT_NEW_ERT: u32 = 21 as u32;

// enum vfl_devnode_type
pub const VFL_TYPE_VIDEO: u32 = 0 as u32;
pub const VFL_TYPE_VBI: u32 = 1 as u32;
pub const VFL_TYPE_RADIO: u32 = 2 as u32;
pub const VFL_TYPE_SUBDEV: u32 = 3 as u32;
pub const VFL_TYPE_SDR: u32 = 4 as u32;
pub const VFL_TYPE_TOUCH: u32 = 5 as u32;
pub const VFL_TYPE_MAX: u32 = 6 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_01e88f10f10e {
    pub userptr: u64,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_01e88f10f10e {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_01e88f10f10e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_01e88f10f10e>()];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __kfifo {
    pub r#in: u32, // offset=0
    pub out: u32, // offset=4
    _pad_0: [u8; 16],
}
unsafe impl Sync for __kfifo {}
const _: [(); 24] = [(); core::mem::size_of::<__kfifo>()];
const _: [(); 8] = [(); core::mem::align_of::<__kfifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(__kfifo, r#in)];
const _: [(); 4] = [(); core::mem::offset_of!(__kfifo, out)];

// module-local | clang sizeof=107 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct af_list_ev {
    pub tune_freq_khz: u32, // offset=0
    pub pi_code: u16, // offset=4
    pub af_size: u8, // offset=6
    pub af_list: [u8; 100], // offset=7
}
unsafe impl Sync for af_list_ev {}
const _: [(); 107] = [(); core::mem::size_of::<af_list_ev>()];
const _: [(); 1] = [(); core::mem::align_of::<af_list_ev>()];
const _: [(); 0] = [(); core::mem::offset_of!(af_list_ev, tune_freq_khz)];
const _: [(); 4] = [(); core::mem::offset_of!(af_list_ev, pi_code)];
const _: [(); 6] = [(); core::mem::offset_of!(af_list_ev, af_size)];
const _: [(); 7] = [(); core::mem::offset_of!(af_list_ev, af_list)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 120],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 40],
    pub f_flags: u32, // offset=40
    _pad_1: [u8; 132],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 40] = [(); core::mem::offset_of!(file, f_flags)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fm_power_vreg_data {
    pub reg: *mut regulator, // offset=0
    pub name: *const u8, // offset=8
    pub low_vol_level: u32, // offset=16
    pub high_vol_level: u32, // offset=20
    pub vdd_load: i32, // offset=24
    pub is_enabled: bool, // offset=28
    _pad_0: [u8; 3],
}
unsafe impl Sync for fm_power_vreg_data {}
const _: [(); 32] = [(); core::mem::size_of::<fm_power_vreg_data>()];
const _: [(); 8] = [(); core::mem::align_of::<fm_power_vreg_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fm_power_vreg_data, reg)];
const _: [(); 8] = [(); core::mem::offset_of!(fm_power_vreg_data, name)];
const _: [(); 16] = [(); core::mem::offset_of!(fm_power_vreg_data, low_vol_level)];
const _: [(); 20] = [(); core::mem::offset_of!(fm_power_vreg_data, high_vol_level)];
const _: [(); 24] = [(); core::mem::offset_of!(fm_power_vreg_data, vdd_load)];
const _: [(); 28] = [(); core::mem::offset_of!(fm_power_vreg_data, is_enabled)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 1128],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 2],
    pub addr: u16, // offset=2
    _pad_1: [u8; 20],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_2: [u8; 4],
    pub irq: i32, // offset=860
    _pad_3: [u8; 32],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];
const _: [(); 860] = [(); core::mem::offset_of!(i2c_client, irq)];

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
    _pad_1: [u8; 24],
    pub driver: device_driver, // offset=48
    pub id_table: *const i2c_device_id, // offset=200
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_driver {}
const _: [(); 248] = [(); core::mem::size_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_driver, remove)];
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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kfifo {
    pub kfifo: __kfifo, // offset=0
}
unsafe impl Sync for kfifo {}
const _: [(); 24] = [(); core::mem::size_of::<kfifo>()];
const _: [(); 8] = [(); core::mem::align_of::<kfifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(kfifo, kfifo)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// module-local | clang sizeof=112 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtc6226_af_info {
    pub inval_freq_cnt: u8, // offset=0
    pub cnt: u8, // offset=1
    pub size: u8, // offset=2
    pub index: u8, // offset=3
    pub pi: u16, // offset=4
    _pad_0: [u8; 2],
    pub orig_freq_khz: u32, // offset=8
    pub af_list: [u32; 25], // offset=12
}
unsafe impl Sync for rtc6226_af_info {}
const _: [(); 112] = [(); core::mem::size_of::<rtc6226_af_info>()];
const _: [(); 4] = [(); core::mem::align_of::<rtc6226_af_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc6226_af_info, inval_freq_cnt)];
const _: [(); 1] = [(); core::mem::offset_of!(rtc6226_af_info, cnt)];
const _: [(); 2] = [(); core::mem::offset_of!(rtc6226_af_info, size)];
const _: [(); 3] = [(); core::mem::offset_of!(rtc6226_af_info, index)];
const _: [(); 4] = [(); core::mem::offset_of!(rtc6226_af_info, pi)];
const _: [(); 8] = [(); core::mem::offset_of!(rtc6226_af_info, orig_freq_khz)];
const _: [(); 12] = [(); core::mem::offset_of!(rtc6226_af_info, af_list)];

// module-local | clang sizeof=3328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtc6226_device {
    pub int_gpio: i32, // offset=0
    pub fm_sw_gpio: i32, // offset=4
    pub ext_ldo_gpio: i32, // offset=8
    pub reset_gpio: i32, // offset=12
    pub vdd_reg: *mut regulator, // offset=16
    pub v4l2_dev: v4l2_device, // offset=24
    pub videodev: video_device, // offset=144
    pub fm_pinctrl: *mut pinctrl, // offset=1376
    pub gpio_state_active: *mut pinctrl_state, // offset=1384
    pub gpio_state_suspend: *mut pinctrl_state, // offset=1392
    pub ctrl_handler: v4l2_ctrl_handler, // offset=1400
    pub vddreg: *mut fm_power_vreg_data, // offset=1600
    pub vioreg: *mut fm_power_vreg_data, // offset=1608
    pub band: i32, // offset=1616
    pub space: i32, // offset=1620
    pub users: atomic_t, // offset=1624
    pub mode: u32, // offset=1628
    pub seek_tune_status: u8, // offset=1632
    pub rssi_th: u8, // offset=1633
    pub registers: [u16; 32], // offset=1634
    _pad_0: [u8; 6],
    pub read_queue: wait_queue_head, // offset=1704
    pub irq: i32, // offset=1728
    pub tuned_freq_khz: i32, // offset=1732
    pub dwell_time_sec: i32, // offset=1736
    _pad_1: [u8; 4],
    pub lock: mutex, // offset=1744
    pub buffer: *mut u8, // offset=1768
    pub is_search_cancelled: bool, // offset=1776
    pub g_search_mode: u8, // offset=1777
    pub srch_list: rtc6226_srch_list_compl, // offset=1778
    _pad_2: [u8; 1],
    pub buf_lock: [spinlock; 13], // offset=1820
    pub recv_conf: rtc6226_recv_conf_req, // offset=1872
    pub wqueue: *mut workqueue_struct, // offset=1880
    pub wqueue_scan: *mut workqueue_struct, // offset=1888
    pub wqueue_rds: *mut workqueue_struct, // offset=1896
    pub rds_worker: work_struct, // offset=1904
    pub af_info1: rtc6226_af_info, // offset=1936
    pub af_info2: rtc6226_af_info, // offset=2048
    pub work: delayed_work, // offset=2160
    pub work_scan: delayed_work, // offset=2248
    pub event_queue: wait_queue_head, // offset=2336
    pub write_buf: [u8; 3], // offset=2360
    pub read_buf: [u8; 2], // offset=2363
    _pad_3: [u8; 1],
    pub pi: u16, // offset=2366
    pub pty: u8, // offset=2368
    _pad_4: [u8; 1],
    pub block: [u16; 4], // offset=2370
    pub rt_display: [u8; 64], // offset=2378
    pub rt_tmp0: [u8; 64], // offset=2442
    pub rt_tmp1: [u8; 64], // offset=2506
    pub rt_cnt: [u8; 64], // offset=2570
    pub rt_flag: u8, // offset=2634
    pub valid_rt_flg: bool, // offset=2635
    pub ps_display: [u8; 8], // offset=2636
    pub ps_tmp0: [u8; 8], // offset=2644
    pub ps_tmp1: [u8; 8], // offset=2652
    pub ps_cnt: [u8; 8], // offset=2660
    pub bler: [u8; 4], // offset=2668
    pub rt_plus_carrier: u8, // offset=2672
    pub ert_carrier: u8, // offset=2673
    pub ert_buf: [u8; 256], // offset=2674
    pub ert_len: u8, // offset=2930
    pub c_byt_pair_index: u8, // offset=2931
    pub utf_8_flag: u8, // offset=2932
    pub rt_ert_flag: u8, // offset=2933
    pub formatting_dir: u8, // offset=2934
    _pad_5: [u8; 1],
    pub buf_size: u32, // offset=2936
    pub rd_index: u32, // offset=2940
    pub wr_index: u32, // offset=2944
    _pad_6: [u8; 4],
    pub data_buf: [kfifo; 13], // offset=2952
    pub completion: completion, // offset=3264
    pub stci_enabled: bool, // offset=3296
    _pad_7: [u8; 7],
    pub client: *mut i2c_client, // offset=3304
    pub tuner_state: u32, // offset=3312
    pub lna_en: i32, // offset=3316
    pub lna_gain: i32, // offset=3320
    _pad_8: [u8; 4],
}
unsafe impl Sync for rtc6226_device {}
const _: [(); 3328] = [(); core::mem::size_of::<rtc6226_device>()];
const _: [(); 8] = [(); core::mem::align_of::<rtc6226_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc6226_device, int_gpio)];
const _: [(); 4] = [(); core::mem::offset_of!(rtc6226_device, fm_sw_gpio)];
const _: [(); 8] = [(); core::mem::offset_of!(rtc6226_device, ext_ldo_gpio)];
const _: [(); 12] = [(); core::mem::offset_of!(rtc6226_device, reset_gpio)];
const _: [(); 16] = [(); core::mem::offset_of!(rtc6226_device, vdd_reg)];
const _: [(); 24] = [(); core::mem::offset_of!(rtc6226_device, v4l2_dev)];
const _: [(); 144] = [(); core::mem::offset_of!(rtc6226_device, videodev)];
const _: [(); 1376] = [(); core::mem::offset_of!(rtc6226_device, fm_pinctrl)];
const _: [(); 1384] = [(); core::mem::offset_of!(rtc6226_device, gpio_state_active)];
const _: [(); 1392] = [(); core::mem::offset_of!(rtc6226_device, gpio_state_suspend)];
const _: [(); 1400] = [(); core::mem::offset_of!(rtc6226_device, ctrl_handler)];
const _: [(); 1600] = [(); core::mem::offset_of!(rtc6226_device, vddreg)];
const _: [(); 1608] = [(); core::mem::offset_of!(rtc6226_device, vioreg)];
const _: [(); 1616] = [(); core::mem::offset_of!(rtc6226_device, band)];
const _: [(); 1620] = [(); core::mem::offset_of!(rtc6226_device, space)];
const _: [(); 1624] = [(); core::mem::offset_of!(rtc6226_device, users)];
const _: [(); 1628] = [(); core::mem::offset_of!(rtc6226_device, mode)];
const _: [(); 1632] = [(); core::mem::offset_of!(rtc6226_device, seek_tune_status)];
const _: [(); 1633] = [(); core::mem::offset_of!(rtc6226_device, rssi_th)];
const _: [(); 1634] = [(); core::mem::offset_of!(rtc6226_device, registers)];
const _: [(); 1704] = [(); core::mem::offset_of!(rtc6226_device, read_queue)];
const _: [(); 1728] = [(); core::mem::offset_of!(rtc6226_device, irq)];
const _: [(); 1732] = [(); core::mem::offset_of!(rtc6226_device, tuned_freq_khz)];
const _: [(); 1736] = [(); core::mem::offset_of!(rtc6226_device, dwell_time_sec)];
const _: [(); 1744] = [(); core::mem::offset_of!(rtc6226_device, lock)];
const _: [(); 1768] = [(); core::mem::offset_of!(rtc6226_device, buffer)];
const _: [(); 1776] = [(); core::mem::offset_of!(rtc6226_device, is_search_cancelled)];
const _: [(); 1777] = [(); core::mem::offset_of!(rtc6226_device, g_search_mode)];
const _: [(); 1778] = [(); core::mem::offset_of!(rtc6226_device, srch_list)];
const _: [(); 1820] = [(); core::mem::offset_of!(rtc6226_device, buf_lock)];
const _: [(); 1872] = [(); core::mem::offset_of!(rtc6226_device, recv_conf)];
const _: [(); 1880] = [(); core::mem::offset_of!(rtc6226_device, wqueue)];
const _: [(); 1888] = [(); core::mem::offset_of!(rtc6226_device, wqueue_scan)];
const _: [(); 1896] = [(); core::mem::offset_of!(rtc6226_device, wqueue_rds)];
const _: [(); 1904] = [(); core::mem::offset_of!(rtc6226_device, rds_worker)];
const _: [(); 1936] = [(); core::mem::offset_of!(rtc6226_device, af_info1)];
const _: [(); 2048] = [(); core::mem::offset_of!(rtc6226_device, af_info2)];
const _: [(); 2160] = [(); core::mem::offset_of!(rtc6226_device, work)];
const _: [(); 2248] = [(); core::mem::offset_of!(rtc6226_device, work_scan)];
const _: [(); 2336] = [(); core::mem::offset_of!(rtc6226_device, event_queue)];
const _: [(); 2360] = [(); core::mem::offset_of!(rtc6226_device, write_buf)];
const _: [(); 2363] = [(); core::mem::offset_of!(rtc6226_device, read_buf)];
const _: [(); 2366] = [(); core::mem::offset_of!(rtc6226_device, pi)];
const _: [(); 2368] = [(); core::mem::offset_of!(rtc6226_device, pty)];
const _: [(); 2370] = [(); core::mem::offset_of!(rtc6226_device, block)];
const _: [(); 2378] = [(); core::mem::offset_of!(rtc6226_device, rt_display)];
const _: [(); 2442] = [(); core::mem::offset_of!(rtc6226_device, rt_tmp0)];
const _: [(); 2506] = [(); core::mem::offset_of!(rtc6226_device, rt_tmp1)];
const _: [(); 2570] = [(); core::mem::offset_of!(rtc6226_device, rt_cnt)];
const _: [(); 2634] = [(); core::mem::offset_of!(rtc6226_device, rt_flag)];
const _: [(); 2635] = [(); core::mem::offset_of!(rtc6226_device, valid_rt_flg)];
const _: [(); 2636] = [(); core::mem::offset_of!(rtc6226_device, ps_display)];
const _: [(); 2644] = [(); core::mem::offset_of!(rtc6226_device, ps_tmp0)];
const _: [(); 2652] = [(); core::mem::offset_of!(rtc6226_device, ps_tmp1)];
const _: [(); 2660] = [(); core::mem::offset_of!(rtc6226_device, ps_cnt)];
const _: [(); 2668] = [(); core::mem::offset_of!(rtc6226_device, bler)];
const _: [(); 2672] = [(); core::mem::offset_of!(rtc6226_device, rt_plus_carrier)];
const _: [(); 2673] = [(); core::mem::offset_of!(rtc6226_device, ert_carrier)];
const _: [(); 2674] = [(); core::mem::offset_of!(rtc6226_device, ert_buf)];
const _: [(); 2930] = [(); core::mem::offset_of!(rtc6226_device, ert_len)];
const _: [(); 2931] = [(); core::mem::offset_of!(rtc6226_device, c_byt_pair_index)];
const _: [(); 2932] = [(); core::mem::offset_of!(rtc6226_device, utf_8_flag)];
const _: [(); 2933] = [(); core::mem::offset_of!(rtc6226_device, rt_ert_flag)];
const _: [(); 2934] = [(); core::mem::offset_of!(rtc6226_device, formatting_dir)];
const _: [(); 2936] = [(); core::mem::offset_of!(rtc6226_device, buf_size)];
const _: [(); 2940] = [(); core::mem::offset_of!(rtc6226_device, rd_index)];
const _: [(); 2944] = [(); core::mem::offset_of!(rtc6226_device, wr_index)];
const _: [(); 2952] = [(); core::mem::offset_of!(rtc6226_device, data_buf)];
const _: [(); 3264] = [(); core::mem::offset_of!(rtc6226_device, completion)];
const _: [(); 3296] = [(); core::mem::offset_of!(rtc6226_device, stci_enabled)];
const _: [(); 3304] = [(); core::mem::offset_of!(rtc6226_device, client)];
const _: [(); 3312] = [(); core::mem::offset_of!(rtc6226_device, tuner_state)];
const _: [(); 3316] = [(); core::mem::offset_of!(rtc6226_device, lna_en)];
const _: [(); 3320] = [(); core::mem::offset_of!(rtc6226_device, lna_gain)];

// module-local | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtc6226_recv_conf_req {
    pub emphasis: u16, // offset=0
    pub ch_spacing: u16, // offset=2
    pub band_low_limit: u16, // offset=4
    pub band_high_limit: u16, // offset=6
}
unsafe impl Sync for rtc6226_recv_conf_req {}
const _: [(); 8] = [(); core::mem::size_of::<rtc6226_recv_conf_req>()];
const _: [(); 2] = [(); core::mem::align_of::<rtc6226_recv_conf_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc6226_recv_conf_req, emphasis)];
const _: [(); 2] = [(); core::mem::offset_of!(rtc6226_recv_conf_req, ch_spacing)];
const _: [(); 4] = [(); core::mem::offset_of!(rtc6226_recv_conf_req, band_low_limit)];
const _: [(); 6] = [(); core::mem::offset_of!(rtc6226_recv_conf_req, band_high_limit)];

// module-local | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct rtc6226_rel_freq {
    pub rel_freq_msb: u8, // offset=0
    pub rel_freq_lsb: u8, // offset=1
}
unsafe impl Sync for rtc6226_rel_freq {}
const _: [(); 2] = [(); core::mem::size_of::<rtc6226_rel_freq>()];
const _: [(); 1] = [(); core::mem::align_of::<rtc6226_rel_freq>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc6226_rel_freq, rel_freq_msb)];
const _: [(); 1] = [(); core::mem::offset_of!(rtc6226_rel_freq, rel_freq_lsb)];

// module-local | clang sizeof=41 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct rtc6226_srch_list_compl {
    pub num_stations_found: u8, // offset=0
    pub rel_freq: [rtc6226_rel_freq; 20], // offset=1
}
unsafe impl Sync for rtc6226_srch_list_compl {}
const _: [(); 41] = [(); core::mem::size_of::<rtc6226_srch_list_compl>()];
const _: [(); 1] = [(); core::mem::align_of::<rtc6226_srch_list_compl>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtc6226_srch_list_compl, num_stations_found)];
const _: [(); 1] = [(); core::mem::offset_of!(rtc6226_srch_list_compl, rel_freq)];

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
pub struct tasklet_struct {
    _pad_0: [u8; 40],
}
unsafe impl Sync for tasklet_struct {}
const _: [(); 40] = [(); core::mem::size_of::<tasklet_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<tasklet_struct>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_audio {
    pub index: u32, // offset=0
    pub name: [u8; 32], // offset=4
    pub capability: u32, // offset=36
    pub mode: u32, // offset=40
    _pad_0: [u8; 8],
}
unsafe impl Sync for v4l2_audio {}
const _: [(); 52] = [(); core::mem::size_of::<v4l2_audio>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_audio>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_audio, index)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_audio, name)];
const _: [(); 36] = [(); core::mem::offset_of!(v4l2_audio, capability)];
const _: [(); 40] = [(); core::mem::offset_of!(v4l2_audio, mode)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_buffer {
    pub index: u32, // offset=0
    _pad_0: [u8; 4],
    pub bytesused: u32, // offset=8
    _pad_1: [u8; 52],
    pub m: __anon_rec_01e88f10f10e, // offset=64
    pub length: u32, // offset=72
    _pad_2: [u8; 12],
}
unsafe impl Sync for v4l2_buffer {}
const _: [(); 88] = [(); core::mem::size_of::<v4l2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_buffer, index)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_buffer, bytesused)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_buffer, m)];
const _: [(); 72] = [(); core::mem::offset_of!(v4l2_buffer, length)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_capability {
    pub driver: [u8; 16], // offset=0
    pub card: [u8; 32], // offset=16
    _pad_0: [u8; 36],
    pub capabilities: u32, // offset=84
    pub device_caps: u32, // offset=88
    _pad_1: [u8; 12],
}
unsafe impl Sync for v4l2_capability {}
const _: [(); 104] = [(); core::mem::size_of::<v4l2_capability>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_capability, driver)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_capability, card)];
const _: [(); 84] = [(); core::mem::offset_of!(v4l2_capability, capabilities)];
const _: [(); 88] = [(); core::mem::offset_of!(v4l2_capability, device_caps)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_control {
    pub id: u32, // offset=0
    pub value: i32, // offset=4
}
unsafe impl Sync for v4l2_control {}
const _: [(); 8] = [(); core::mem::size_of::<v4l2_control>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_control, id)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_control, value)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_ctrl_handler {
    _pad_0: [u8; 200],
}
unsafe impl Sync for v4l2_ctrl_handler {}
const _: [(); 200] = [(); core::mem::size_of::<v4l2_ctrl_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl_handler>()];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_device {
    _pad_0: [u8; 120],
}
unsafe impl Sync for v4l2_device {}
const _: [(); 120] = [(); core::mem::size_of::<v4l2_device>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_device>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_file_operations {
    pub owner: *mut module, // offset=0
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=8
    _pad_0: [u8; 8],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=24
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=32
    _pad_1: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut file) -> i32>, // offset=56
    pub release: Option<unsafe extern "C" fn(*mut file) -> i32>, // offset=64
}
unsafe impl Sync for v4l2_file_operations {}
const _: [(); 72] = [(); core::mem::size_of::<v4l2_file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_file_operations, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_file_operations, read)];
const _: [(); 24] = [(); core::mem::offset_of!(v4l2_file_operations, poll)];
const _: [(); 32] = [(); core::mem::offset_of!(v4l2_file_operations, unlocked_ioctl)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_file_operations, open)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_file_operations, release)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_frequency {
    _pad_0: [u8; 4],
    pub r#type: u32, // offset=4
    pub frequency: u32, // offset=8
    _pad_1: [u8; 32],
}
unsafe impl Sync for v4l2_frequency {}
const _: [(); 44] = [(); core::mem::size_of::<v4l2_frequency>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_frequency>()];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_frequency, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_frequency, frequency)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_hw_freq_seek {
    _pad_0: [u8; 8],
    pub seek_upward: u32, // offset=8
    _pad_1: [u8; 36],
}
unsafe impl Sync for v4l2_hw_freq_seek {}
const _: [(); 48] = [(); core::mem::size_of::<v4l2_hw_freq_seek>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_hw_freq_seek>()];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_hw_freq_seek, seek_upward)];

// kernel-abi | clang sizeof=936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_ioctl_ops {
    pub vidioc_querycap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_capability) -> i32>, // offset=0
    _pad_0: [u8; 424],
    pub vidioc_dqbuf: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_buffer) -> i32>, // offset=432
    _pad_1: [u8; 184],
    pub vidioc_g_audio: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_audio) -> i32>, // offset=624
    _pad_2: [u8; 144],
    pub vidioc_g_tuner: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_tuner) -> i32>, // offset=776
    pub vidioc_s_tuner: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *const v4l2_tuner) -> i32>, // offset=784
    pub vidioc_g_frequency: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_frequency) -> i32>, // offset=792
    pub vidioc_s_frequency: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *const v4l2_frequency) -> i32>, // offset=800
    _pad_3: [u8; 24],
    pub vidioc_s_hw_freq_seek: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *const v4l2_hw_freq_seek) -> i32>, // offset=832
    _pad_4: [u8; 96],
}
unsafe impl Sync for v4l2_ioctl_ops {}
const _: [(); 936] = [(); core::mem::size_of::<v4l2_ioctl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ioctl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_querycap)];
const _: [(); 432] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_dqbuf)];
const _: [(); 624] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_audio)];
const _: [(); 776] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_tuner)];
const _: [(); 784] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_tuner)];
const _: [(); 792] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_frequency)];
const _: [(); 800] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_frequency)];
const _: [(); 832] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_hw_freq_seek)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_tuner {
    pub index: u32, // offset=0
    pub name: [u8; 32], // offset=4
    pub r#type: u32, // offset=36
    pub capability: u32, // offset=40
    pub rangelow: u32, // offset=44
    pub rangehigh: u32, // offset=48
    pub rxsubchans: u32, // offset=52
    pub audmode: u32, // offset=56
    pub signal: i32, // offset=60
    _pad_0: [u8; 20],
}
unsafe impl Sync for v4l2_tuner {}
const _: [(); 84] = [(); core::mem::size_of::<v4l2_tuner>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_tuner>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_tuner, index)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_tuner, name)];
const _: [(); 36] = [(); core::mem::offset_of!(v4l2_tuner, r#type)];
const _: [(); 40] = [(); core::mem::offset_of!(v4l2_tuner, capability)];
const _: [(); 44] = [(); core::mem::offset_of!(v4l2_tuner, rangelow)];
const _: [(); 48] = [(); core::mem::offset_of!(v4l2_tuner, rangehigh)];
const _: [(); 52] = [(); core::mem::offset_of!(v4l2_tuner, rxsubchans)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_tuner, audmode)];
const _: [(); 60] = [(); core::mem::offset_of!(v4l2_tuner, signal)];

// kernel-abi | clang sizeof=1232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct video_device {
    _pad_0: [u8; 168],
    pub fops: *const v4l2_file_operations, // offset=168
    pub device_caps: u32, // offset=176
    _pad_1: [u8; 836],
    pub v4l2_dev: *mut v4l2_device, // offset=1016
    _pad_2: [u8; 32],
    pub name: [u8; 64], // offset=1056
    _pad_3: [u8; 64],
    pub release: Option<unsafe extern "C" fn(*mut video_device)>, // offset=1184
    pub ioctl_ops: *const v4l2_ioctl_ops, // offset=1192
    _pad_4: [u8; 32],
}
unsafe impl Sync for video_device {}
const _: [(); 1232] = [(); core::mem::size_of::<video_device>()];
const _: [(); 8] = [(); core::mem::align_of::<video_device>()];
const _: [(); 168] = [(); core::mem::offset_of!(video_device, fops)];
const _: [(); 176] = [(); core::mem::offset_of!(video_device, device_caps)];
const _: [(); 1016] = [(); core::mem::offset_of!(video_device, v4l2_dev)];
const _: [(); 1056] = [(); core::mem::offset_of!(video_device, name)];
const _: [(); 1184] = [(); core::mem::offset_of!(video_device, release)];
const _: [(); 1192] = [(); core::mem::offset_of!(video_device, ioctl_ops)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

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

