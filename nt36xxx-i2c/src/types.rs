// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum RST_COMPLETE_STATE
pub const RESET_STATE_INIT: u32 = 160 as u32;
pub const RESET_STATE_REK: u32 = 161 as u32;
pub const RESET_STATE_REK_FINISH: u32 = 162 as u32;
pub const RESET_STATE_NORMAL_RUN: u32 = 163 as u32;
pub const RESET_STATE_MAX: u32 = 175 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum panel_event_notification_type
pub const DRM_PANEL_EVENT_NONE: u32 = 0 as u32;
pub const DRM_PANEL_EVENT_BLANK: u32 = 1 as u32;
pub const DRM_PANEL_EVENT_UNBLANK: u32 = 2 as u32;
pub const DRM_PANEL_EVENT_BLANK_LP: u32 = 3 as u32;
pub const DRM_PANEL_EVENT_FPS_CHANGE: u32 = 4 as u32;
pub const DRM_PANEL_EVENT_HBM_ON: u32 = 5 as u32;
pub const DRM_PANEL_EVENT_HBM_OFF: u32 = 6 as u32;
pub const DRM_PANEL_EVENT_MAX: u32 = 7 as u32;

// enum panel_event_notifier_client
pub const PANEL_EVENT_NOTIFIER_CLIENT_PRIMARY_TOUCH: u32 = 0 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_SECONDARY_TOUCH: u32 = 1 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_ECM: u32 = 2 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_BATTERY_CHARGER: u32 = 3 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_FINGERPRINT: u32 = 4 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_FINGERPRINT_SECOND: u32 = 5 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_THERMAL: u32 = 6 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_THERMAL_SECOND: u32 = 7 as u32;
pub const PANEL_EVENT_NOTIFIER_CLIENT_MAX: u32 = 8 as u32;

// enum panel_event_notifier_tag
pub const PANEL_EVENT_NOTIFICATION_NONE: u32 = 0 as u32;
pub const PANEL_EVENT_NOTIFICATION_PRIMARY: u32 = 1 as u32;
pub const PANEL_EVENT_NOTIFICATION_SECONDARY: u32 = 2 as u32;
pub const PANEL_EVENT_NOTIFICATION_MAX: u32 = 3 as u32;

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2c174160e6f2 {
    pub cnts: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_2c174160e6f2 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_2c174160e6f2>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2c174160e6f2>()];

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
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 104],
    pub parent: *mut device_node, // offset=104
    _pad_1: [u8; 96],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 104] = [(); core::mem::offset_of!(device_node, parent)];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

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
    _pad_0: [u8; 1128],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 24],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_1: [u8; 4],
    pub irq: i32, // offset=860
    _pad_2: [u8; 32],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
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

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_dev {
    pub name: *const u8, // offset=0
    pub phys: *const u8, // offset=8
    _pad_0: [u8; 8],
    pub id: input_id, // offset=24
    pub propbit: [u64; 1], // offset=32
    pub evbit: [u64; 1], // offset=40
    pub keybit: [u64; 12], // offset=48
    _pad_1: [u8; 1304],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_dev, name)];
const _: [(); 8] = [(); core::mem::offset_of!(input_dev, phys)];
const _: [(); 24] = [(); core::mem::offset_of!(input_dev, id)];
const _: [(); 32] = [(); core::mem::offset_of!(input_dev, propbit)];
const _: [(); 40] = [(); core::mem::offset_of!(input_dev, evbit)];
const _: [(); 48] = [(); core::mem::offset_of!(input_dev, keybit)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_id {
    pub bustype: u16, // offset=0
    _pad_0: [u8; 6],
}
unsafe impl Sync for input_id {}
const _: [(); 8] = [(); core::mem::size_of::<input_id>()];
const _: [(); 2] = [(); core::mem::align_of::<input_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_id, bustype)];

// kernel-abi | clang sizeof=512 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct irq_desc {
    _pad_0: [u8; 136],
    pub depth: u32, // offset=136
    _pad_1: [u8; 372],
}
unsafe impl Sync for irq_desc {}
const _: [(); 512] = [(); core::mem::size_of::<irq_desc>()];
const _: [(); 64] = [(); core::mem::align_of::<irq_desc>()];
const _: [(); 136] = [(); core::mem::offset_of!(irq_desc, depth)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_flash_data {
    pub lock: rwlock, // offset=0
    pub client: *mut i2c_client, // offset=8
}
unsafe impl Sync for nvt_flash_data {}
const _: [(); 16] = [(); core::mem::size_of::<nvt_flash_data>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_flash_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_flash_data, lock)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_flash_data, client)];

// module-local | clang sizeof=1312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_data {
    pub client: *mut i2c_client, // offset=0
    pub input_dev: *mut input_dev, // offset=8
    pub nvt_fwu_work: delayed_work, // offset=16
    pub addr: u16, // offset=104
    pub phys: [i8; 32], // offset=106
    _pad_0: [u8; 6],
    pub id: *const i2c_device_id, // offset=144
    pub drm_panel_notif: notifier_block, // offset=152
    pub fw_ver: u8, // offset=176
    pub x_num: u8, // offset=177
    pub y_num: u8, // offset=178
    _pad_1: [u8; 1],
    pub abs_x_max: u16, // offset=180
    pub abs_y_max: u16, // offset=182
    pub max_touch_num: u8, // offset=184
    pub max_button_num: u8, // offset=185
    _pad_2: [u8; 2],
    pub int_trigger_type: u32, // offset=188
    pub irq_gpio: i32, // offset=192
    pub irq_flags: u32, // offset=196
    pub reset_gpio: i32, // offset=200
    pub reset_flags: u32, // offset=204
    pub lock: mutex, // offset=208
    pub mmap: *const nvt_ts_mem_map, // offset=232
    pub carrier_system: u8, // offset=240
    _pad_3: [u8; 1],
    pub nvt_pid: u16, // offset=242
    pub xbuf: [u8; 1025], // offset=244
    _pad_4: [u8; 3],
    pub xbuf_lock: mutex, // offset=1272
    pub irq_enabled: bool, // offset=1296
    _pad_5: [u8; 7],
    pub notifier_cookie: *mut core::ffi::c_void, // offset=1304
}
unsafe impl Sync for nvt_ts_data {}
const _: [(); 1312] = [(); core::mem::size_of::<nvt_ts_data>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_ts_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_data, input_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_data, nvt_fwu_work)];
const _: [(); 104] = [(); core::mem::offset_of!(nvt_ts_data, addr)];
const _: [(); 106] = [(); core::mem::offset_of!(nvt_ts_data, phys)];
const _: [(); 144] = [(); core::mem::offset_of!(nvt_ts_data, id)];
const _: [(); 152] = [(); core::mem::offset_of!(nvt_ts_data, drm_panel_notif)];
const _: [(); 176] = [(); core::mem::offset_of!(nvt_ts_data, fw_ver)];
const _: [(); 177] = [(); core::mem::offset_of!(nvt_ts_data, x_num)];
const _: [(); 178] = [(); core::mem::offset_of!(nvt_ts_data, y_num)];
const _: [(); 180] = [(); core::mem::offset_of!(nvt_ts_data, abs_x_max)];
const _: [(); 182] = [(); core::mem::offset_of!(nvt_ts_data, abs_y_max)];
const _: [(); 184] = [(); core::mem::offset_of!(nvt_ts_data, max_touch_num)];
const _: [(); 185] = [(); core::mem::offset_of!(nvt_ts_data, max_button_num)];
const _: [(); 188] = [(); core::mem::offset_of!(nvt_ts_data, int_trigger_type)];
const _: [(); 192] = [(); core::mem::offset_of!(nvt_ts_data, irq_gpio)];
const _: [(); 196] = [(); core::mem::offset_of!(nvt_ts_data, irq_flags)];
const _: [(); 200] = [(); core::mem::offset_of!(nvt_ts_data, reset_gpio)];
const _: [(); 204] = [(); core::mem::offset_of!(nvt_ts_data, reset_flags)];
const _: [(); 208] = [(); core::mem::offset_of!(nvt_ts_data, lock)];
const _: [(); 232] = [(); core::mem::offset_of!(nvt_ts_data, mmap)];
const _: [(); 240] = [(); core::mem::offset_of!(nvt_ts_data, carrier_system)];
const _: [(); 242] = [(); core::mem::offset_of!(nvt_ts_data, nvt_pid)];
const _: [(); 244] = [(); core::mem::offset_of!(nvt_ts_data, xbuf)];
const _: [(); 1272] = [(); core::mem::offset_of!(nvt_ts_data, xbuf_lock)];
const _: [(); 1296] = [(); core::mem::offset_of!(nvt_ts_data, irq_enabled)];
const _: [(); 1304] = [(); core::mem::offset_of!(nvt_ts_data, notifier_cookie)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_hw_info {
    pub carrier_system: u8, // offset=0
    pub hw_crc: u8, // offset=1
}
unsafe impl Sync for nvt_ts_hw_info {}
const _: [(); 2] = [(); core::mem::size_of::<nvt_ts_hw_info>()];
const _: [(); 1] = [(); core::mem::align_of::<nvt_ts_hw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_hw_info, carrier_system)];
const _: [(); 1] = [(); core::mem::offset_of!(nvt_ts_hw_info, hw_crc)];

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_mem_map {
    pub EVENT_BUF_ADDR: u32, // offset=0
    pub RAW_PIPE0_ADDR: u32, // offset=4
    pub RAW_PIPE1_ADDR: u32, // offset=8
    pub BASELINE_ADDR: u32, // offset=12
    pub BASELINE_BTN_ADDR: u32, // offset=16
    pub DIFF_PIPE0_ADDR: u32, // offset=20
    pub DIFF_PIPE1_ADDR: u32, // offset=24
    pub RAW_BTN_PIPE0_ADDR: u32, // offset=28
    pub RAW_BTN_PIPE1_ADDR: u32, // offset=32
    pub DIFF_BTN_PIPE0_ADDR: u32, // offset=36
    pub DIFF_BTN_PIPE1_ADDR: u32, // offset=40
    pub READ_FLASH_CHECKSUM_ADDR: u32, // offset=44
    pub RW_FLASH_DATA_ADDR: u32, // offset=48
}
unsafe impl Sync for nvt_ts_mem_map {}
const _: [(); 52] = [(); core::mem::size_of::<nvt_ts_mem_map>()];
const _: [(); 4] = [(); core::mem::align_of::<nvt_ts_mem_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_mem_map, EVENT_BUF_ADDR)];
const _: [(); 4] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_PIPE0_ADDR)];
const _: [(); 8] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_PIPE1_ADDR)];
const _: [(); 12] = [(); core::mem::offset_of!(nvt_ts_mem_map, BASELINE_ADDR)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_mem_map, BASELINE_BTN_ADDR)];
const _: [(); 20] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_PIPE0_ADDR)];
const _: [(); 24] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_PIPE1_ADDR)];
const _: [(); 28] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_BTN_PIPE0_ADDR)];
const _: [(); 32] = [(); core::mem::offset_of!(nvt_ts_mem_map, RAW_BTN_PIPE1_ADDR)];
const _: [(); 36] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_BTN_PIPE0_ADDR)];
const _: [(); 40] = [(); core::mem::offset_of!(nvt_ts_mem_map, DIFF_BTN_PIPE1_ADDR)];
const _: [(); 44] = [(); core::mem::offset_of!(nvt_ts_mem_map, READ_FLASH_CHECKSUM_ADDR)];
const _: [(); 48] = [(); core::mem::offset_of!(nvt_ts_mem_map, RW_FLASH_DATA_ADDR)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvt_ts_trim_id_table {
    pub id: [u8; 6], // offset=0
    pub mask: [u8; 6], // offset=6
    _pad_0: [u8; 4],
    pub mmap: *const nvt_ts_mem_map, // offset=16
    pub hwinfo: *const nvt_ts_hw_info, // offset=24
}
unsafe impl Sync for nvt_ts_trim_id_table {}
const _: [(); 32] = [(); core::mem::size_of::<nvt_ts_trim_id_table>()];
const _: [(); 8] = [(); core::mem::align_of::<nvt_ts_trim_id_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, id)];
const _: [(); 6] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, mask)];
const _: [(); 16] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, mmap)];
const _: [(); 24] = [(); core::mem::offset_of!(nvt_ts_trim_id_table, hwinfo)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct panel_event_notification {
    pub notif_type: u32, // offset=0
    pub notif_data: panel_event_notification_data, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for panel_event_notification {}
const _: [(); 24] = [(); core::mem::size_of::<panel_event_notification>()];
const _: [(); 8] = [(); core::mem::align_of::<panel_event_notification>()];
const _: [(); 0] = [(); core::mem::offset_of!(panel_event_notification, notif_type)];
const _: [(); 4] = [(); core::mem::offset_of!(panel_event_notification, notif_data)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct panel_event_notification_data {
    pub old_fps: u32, // offset=0
    pub new_fps: u32, // offset=4
    pub early_trigger: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for panel_event_notification_data {}
const _: [(); 12] = [(); core::mem::size_of::<panel_event_notification_data>()];
const _: [(); 4] = [(); core::mem::align_of::<panel_event_notification_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(panel_event_notification_data, old_fps)];
const _: [(); 4] = [(); core::mem::offset_of!(panel_event_notification_data, new_fps)];
const _: [(); 8] = [(); core::mem::offset_of!(panel_event_notification_data, early_trigger)];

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
    _pad_1: [u8; 16],
    pub proc_lseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=40
    pub proc_release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=48
    _pad_2: [u8; 32],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(proc_ops, proc_open)];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 40] = [(); core::mem::offset_of!(proc_ops, proc_lseek)];
const _: [(); 48] = [(); core::mem::offset_of!(proc_ops, proc_release)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qrwlock {
    pub cnts: atomic_t, // offset=0
    pub wait_lock: qspinlock, // offset=4
}
unsafe impl Sync for qrwlock {}
const _: [(); 8] = [(); core::mem::size_of::<qrwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qrwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qrwlock, cnts)];
const _: [(); 4] = [(); core::mem::offset_of!(qrwlock, wait_lock)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rwlock {
    pub raw_lock: qrwlock, // offset=0
}
unsafe impl Sync for rwlock {}
const _: [(); 8] = [(); core::mem::size_of::<rwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<rwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(rwlock, raw_lock)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 112],
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_operations {
    pub start: Option<unsafe extern "C" fn(*mut seq_file, *mut i64) -> *mut core::ffi::c_void>, // offset=0
    pub stop: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void)>, // offset=8
    pub next: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void, *mut i64) -> *mut core::ffi::c_void>, // offset=16
    pub show: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, // offset=24
}
unsafe impl Sync for seq_operations {}
const _: [(); 32] = [(); core::mem::size_of::<seq_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(seq_operations, start)];
const _: [(); 8] = [(); core::mem::offset_of!(seq_operations, stop)];
const _: [(); 16] = [(); core::mem::offset_of!(seq_operations, next)];
const _: [(); 24] = [(); core::mem::offset_of!(seq_operations, show)];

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

