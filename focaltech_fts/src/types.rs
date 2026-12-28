// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum FW_STATUS
pub const FTS_RUN_IN_ERROR: u32 = 0 as u32;
pub const FTS_RUN_IN_APP: u32 = 1 as u32;
pub const FTS_RUN_IN_ROM: u32 = 2 as u32;
pub const FTS_RUN_IN_PRAM: u32 = 3 as u32;
pub const FTS_RUN_IN_BOOTLOADER: u32 = 4 as u32;

// enum _ex_mode
pub const MODE_GLOVE: u32 = 0 as u32;
pub const MODE_COVER: u32 = 1 as u32;
pub const MODE_CHARGER: u32 = 2 as u32;
pub const REPORT_RATE: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_touch_drivers_focaltech_touch_focaltech_ex_fun_c_60_1_
pub const RWREG_OP_READ: u32 = 0 as u32;
pub const RWREG_OP_WRITE: u32 = 1 as u32;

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574891de4a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574891de4a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574891de4a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574891de4a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_05748921cd80 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_05748921cd80 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_05748921cd80>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_05748921cd80>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574892a2205 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574892a2205 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574892a2205>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574892a2205>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574892e0adc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574892e0adc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574892e0adc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574892e0adc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574892e8db3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574892e8db3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574892e8db3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574892e8db3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_05748932768a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_05748932768a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_05748932768a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_05748932768a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574893acb0f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574893acb0f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574893acb0f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574893acb0f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0574893eb3e6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0574893eb3e6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0574893eb3e6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0574893eb3e6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_10e1371b1537 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_10e1371b1537 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_10e1371b1537>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_10e1371b1537>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5774936c1f70 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5774936c1f70 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5774936c1f70>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5774936c1f70>()];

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
pub struct __anon_rec_a5ea4cfb301d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5ea4cfb301d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5ea4cfb301d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5ea4cfb301d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5ea4d0384a2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5ea4d0384a2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5ea4d0384a2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5ea4d0384a2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5ea4d07f050 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5ea4d07f050 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5ea4d07f050>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5ea4d07f050>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_beb9abf1906f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_beb9abf1906f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_beb9abf1906f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_beb9abf1906f>()];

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
pub struct __anon_rec_fbb9757ce1ab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fbb9757ce1ab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fbb9757ce1ab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fbb9757ce1ab>()];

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

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct delayed_work {
    _pad_0: [u8; 88],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 40],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_1: [u8; 592],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ft_chip_t {
    pub r#type: u64, // offset=0
    pub chip_idh: u8, // offset=8
    pub chip_idl: u8, // offset=9
    pub rom_idh: u8, // offset=10
    pub rom_idl: u8, // offset=11
    pub pb_idh: u8, // offset=12
    pub pb_idl: u8, // offset=13
    pub bl_idh: u8, // offset=14
    pub bl_idl: u8, // offset=15
}
unsafe impl Sync for ft_chip_t {}
const _: [(); 16] = [(); core::mem::size_of::<ft_chip_t>()];
const _: [(); 8] = [(); core::mem::align_of::<ft_chip_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(ft_chip_t, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(ft_chip_t, chip_idh)];
const _: [(); 9] = [(); core::mem::offset_of!(ft_chip_t, chip_idl)];
const _: [(); 10] = [(); core::mem::offset_of!(ft_chip_t, rom_idh)];
const _: [(); 11] = [(); core::mem::offset_of!(ft_chip_t, rom_idl)];
const _: [(); 12] = [(); core::mem::offset_of!(ft_chip_t, pb_idh)];
const _: [(); 13] = [(); core::mem::offset_of!(ft_chip_t, pb_idl)];
const _: [(); 14] = [(); core::mem::offset_of!(ft_chip_t, bl_idh)];
const _: [(); 15] = [(); core::mem::offset_of!(ft_chip_t, bl_idl)];

// module-local | clang sizeof=26 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_gesture_st {
    pub gesture_id: u8, // offset=0
    pub point_num: u8, // offset=1
    pub coordinate_x: [u16; 6], // offset=2
    pub coordinate_y: [u16; 6], // offset=14
}
unsafe impl Sync for fts_gesture_st {}
const _: [(); 26] = [(); core::mem::size_of::<fts_gesture_st>()];
const _: [(); 2] = [(); core::mem::align_of::<fts_gesture_st>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_gesture_st, gesture_id)];
const _: [(); 1] = [(); core::mem::offset_of!(fts_gesture_st, point_num)];
const _: [(); 2] = [(); core::mem::offset_of!(fts_gesture_st, coordinate_x)];
const _: [(); 14] = [(); core::mem::offset_of!(fts_gesture_st, coordinate_y)];

// module-local | clang sizeof=672 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_ts_data {
    pub client: *mut i2c_client, // offset=0
    pub spi: *mut spi_device, // offset=8
    pub dev: *mut device, // offset=16
    pub input_dev: *mut input_dev, // offset=24
    pub pdata: *mut fts_ts_platform_data, // offset=32
    pub ic_info: ts_ic_info, // offset=40
    pub ts_workqueue: *mut workqueue_struct, // offset=64
    pub fwupg_work: work_struct, // offset=72
    pub esdcheck_work: delayed_work, // offset=104
    pub prc_work: delayed_work, // offset=192
    pub resume_work: work_struct, // offset=280
    pub suspend_work: work_struct, // offset=312
    pub proc: ftxxxx_proc, // offset=344
    pub irq_lock: spinlock, // offset=376
    _pad_0: [u8; 4],
    pub report_mutex: mutex, // offset=384
    pub bus_lock: mutex, // offset=408
    pub transition_lock: mutex, // offset=432
    pub irq: i32, // offset=456
    pub log_level: i32, // offset=460
    pub fw_is_running: i32, // offset=464
    pub dummy_byte: i32, // offset=468
    pub suspended: bool, // offset=472
    pub fw_loading: bool, // offset=473
    pub irq_disabled: bool, // offset=474
    pub power_disabled: bool, // offset=475
    pub glove_mode: bool, // offset=476
    pub cover_mode: bool, // offset=477
    pub charger_mode: bool, // offset=478
    pub gesture_mode: bool, // offset=479
    pub report_rate: i32, // offset=480
    _pad_1: [u8; 4],
    pub events: *mut ts_event, // offset=488
    pub bus_tx_buf: *mut u8, // offset=496
    pub bus_rx_buf: *mut u8, // offset=504
    pub bus_type: i32, // offset=512
    _pad_2: [u8; 4],
    pub point_buf: *mut u8, // offset=520
    pub notifier_cookie: *mut core::ffi::c_void, // offset=528
    pub pnt_buf_size: i32, // offset=536
    pub touchs: i32, // offset=540
    pub key_state: i32, // offset=544
    pub touch_point: i32, // offset=548
    pub point_num: i32, // offset=552
    _pad_3: [u8; 4],
    pub vdd: *mut regulator, // offset=560
    pub vcc_i2c: *mut regulator, // offset=568
    pub qts_en: bool, // offset=576
    _pad_4: [u8; 7],
    pub tui_transition_lock: mutex, // offset=584
    pub pinctrl: *mut pinctrl, // offset=608
    pub pins_active: *mut pinctrl_state, // offset=616
    pub pins_suspend: *mut pinctrl_state, // offset=624
    pub pins_release: *mut pinctrl_state, // offset=632
    pub fb_notif: notifier_block, // offset=640
    pub delayed_vm_probe_pending: atomic_t, // offset=664
    _pad_5: [u8; 4],
}
unsafe impl Sync for fts_ts_data {}
const _: [(); 672] = [(); core::mem::size_of::<fts_ts_data>()];
const _: [(); 8] = [(); core::mem::align_of::<fts_ts_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_ts_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(fts_ts_data, spi)];
const _: [(); 16] = [(); core::mem::offset_of!(fts_ts_data, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(fts_ts_data, input_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(fts_ts_data, pdata)];
const _: [(); 40] = [(); core::mem::offset_of!(fts_ts_data, ic_info)];
const _: [(); 64] = [(); core::mem::offset_of!(fts_ts_data, ts_workqueue)];
const _: [(); 72] = [(); core::mem::offset_of!(fts_ts_data, fwupg_work)];
const _: [(); 104] = [(); core::mem::offset_of!(fts_ts_data, esdcheck_work)];
const _: [(); 192] = [(); core::mem::offset_of!(fts_ts_data, prc_work)];
const _: [(); 280] = [(); core::mem::offset_of!(fts_ts_data, resume_work)];
const _: [(); 312] = [(); core::mem::offset_of!(fts_ts_data, suspend_work)];
const _: [(); 344] = [(); core::mem::offset_of!(fts_ts_data, proc)];
const _: [(); 376] = [(); core::mem::offset_of!(fts_ts_data, irq_lock)];
const _: [(); 384] = [(); core::mem::offset_of!(fts_ts_data, report_mutex)];
const _: [(); 408] = [(); core::mem::offset_of!(fts_ts_data, bus_lock)];
const _: [(); 432] = [(); core::mem::offset_of!(fts_ts_data, transition_lock)];
const _: [(); 456] = [(); core::mem::offset_of!(fts_ts_data, irq)];
const _: [(); 460] = [(); core::mem::offset_of!(fts_ts_data, log_level)];
const _: [(); 464] = [(); core::mem::offset_of!(fts_ts_data, fw_is_running)];
const _: [(); 468] = [(); core::mem::offset_of!(fts_ts_data, dummy_byte)];
const _: [(); 472] = [(); core::mem::offset_of!(fts_ts_data, suspended)];
const _: [(); 473] = [(); core::mem::offset_of!(fts_ts_data, fw_loading)];
const _: [(); 474] = [(); core::mem::offset_of!(fts_ts_data, irq_disabled)];
const _: [(); 475] = [(); core::mem::offset_of!(fts_ts_data, power_disabled)];
const _: [(); 476] = [(); core::mem::offset_of!(fts_ts_data, glove_mode)];
const _: [(); 477] = [(); core::mem::offset_of!(fts_ts_data, cover_mode)];
const _: [(); 478] = [(); core::mem::offset_of!(fts_ts_data, charger_mode)];
const _: [(); 479] = [(); core::mem::offset_of!(fts_ts_data, gesture_mode)];
const _: [(); 480] = [(); core::mem::offset_of!(fts_ts_data, report_rate)];
const _: [(); 488] = [(); core::mem::offset_of!(fts_ts_data, events)];
const _: [(); 496] = [(); core::mem::offset_of!(fts_ts_data, bus_tx_buf)];
const _: [(); 504] = [(); core::mem::offset_of!(fts_ts_data, bus_rx_buf)];
const _: [(); 512] = [(); core::mem::offset_of!(fts_ts_data, bus_type)];
const _: [(); 520] = [(); core::mem::offset_of!(fts_ts_data, point_buf)];
const _: [(); 528] = [(); core::mem::offset_of!(fts_ts_data, notifier_cookie)];
const _: [(); 536] = [(); core::mem::offset_of!(fts_ts_data, pnt_buf_size)];
const _: [(); 540] = [(); core::mem::offset_of!(fts_ts_data, touchs)];
const _: [(); 544] = [(); core::mem::offset_of!(fts_ts_data, key_state)];
const _: [(); 548] = [(); core::mem::offset_of!(fts_ts_data, touch_point)];
const _: [(); 552] = [(); core::mem::offset_of!(fts_ts_data, point_num)];
const _: [(); 560] = [(); core::mem::offset_of!(fts_ts_data, vdd)];
const _: [(); 568] = [(); core::mem::offset_of!(fts_ts_data, vcc_i2c)];
const _: [(); 576] = [(); core::mem::offset_of!(fts_ts_data, qts_en)];
const _: [(); 584] = [(); core::mem::offset_of!(fts_ts_data, tui_transition_lock)];
const _: [(); 608] = [(); core::mem::offset_of!(fts_ts_data, pinctrl)];
const _: [(); 616] = [(); core::mem::offset_of!(fts_ts_data, pins_active)];
const _: [(); 624] = [(); core::mem::offset_of!(fts_ts_data, pins_suspend)];
const _: [(); 632] = [(); core::mem::offset_of!(fts_ts_data, pins_release)];
const _: [(); 640] = [(); core::mem::offset_of!(fts_ts_data, fb_notif)];
const _: [(); 664] = [(); core::mem::offset_of!(fts_ts_data, delayed_vm_probe_pending)];

// module-local | clang sizeof=96 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_ts_platform_data {
    pub r#type: u32, // offset=0
    pub irq_gpio: u32, // offset=4
    pub irq_gpio_flags: u32, // offset=8
    pub reset_gpio: u32, // offset=12
    pub reset_gpio_flags: u32, // offset=16
    pub have_key: bool, // offset=20
    _pad_0: [u8; 3],
    pub key_number: u32, // offset=24
    pub keys: [u32; 4], // offset=28
    pub key_y_coords: [u32; 4], // offset=44
    pub key_x_coords: [u32; 4], // offset=60
    pub x_max: u32, // offset=76
    pub y_max: u32, // offset=80
    pub x_min: u32, // offset=84
    pub y_min: u32, // offset=88
    pub max_touch_number: u32, // offset=92
}
unsafe impl Sync for fts_ts_platform_data {}
const _: [(); 96] = [(); core::mem::size_of::<fts_ts_platform_data>()];
const _: [(); 4] = [(); core::mem::align_of::<fts_ts_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_ts_platform_data, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(fts_ts_platform_data, irq_gpio)];
const _: [(); 8] = [(); core::mem::offset_of!(fts_ts_platform_data, irq_gpio_flags)];
const _: [(); 12] = [(); core::mem::offset_of!(fts_ts_platform_data, reset_gpio)];
const _: [(); 16] = [(); core::mem::offset_of!(fts_ts_platform_data, reset_gpio_flags)];
const _: [(); 20] = [(); core::mem::offset_of!(fts_ts_platform_data, have_key)];
const _: [(); 24] = [(); core::mem::offset_of!(fts_ts_platform_data, key_number)];
const _: [(); 28] = [(); core::mem::offset_of!(fts_ts_platform_data, keys)];
const _: [(); 44] = [(); core::mem::offset_of!(fts_ts_platform_data, key_y_coords)];
const _: [(); 60] = [(); core::mem::offset_of!(fts_ts_platform_data, key_x_coords)];
const _: [(); 76] = [(); core::mem::offset_of!(fts_ts_platform_data, x_max)];
const _: [(); 80] = [(); core::mem::offset_of!(fts_ts_platform_data, y_max)];
const _: [(); 84] = [(); core::mem::offset_of!(fts_ts_platform_data, x_min)];
const _: [(); 88] = [(); core::mem::offset_of!(fts_ts_platform_data, y_min)];
const _: [(); 92] = [(); core::mem::offset_of!(fts_ts_platform_data, max_touch_number)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fts_upgrade {
    pub ts_data: *mut fts_ts_data, // offset=0
    pub module_info: *mut upgrade_module, // offset=8
    pub func: *mut upgrade_func, // offset=16
    pub setting_nf: *mut upgrade_setting_nf, // offset=24
    pub module_id: i32, // offset=32
    pub fw_from_request: bool, // offset=36
    _pad_0: [u8; 3],
    pub fw: *mut u8, // offset=40
    pub fw_length: u32, // offset=48
    _pad_1: [u8; 4],
    pub lic: *mut u8, // offset=56
    pub lic_length: u32, // offset=64
    _pad_2: [u8; 4],
}
unsafe impl Sync for fts_upgrade {}
const _: [(); 72] = [(); core::mem::size_of::<fts_upgrade>()];
const _: [(); 8] = [(); core::mem::align_of::<fts_upgrade>()];
const _: [(); 0] = [(); core::mem::offset_of!(fts_upgrade, ts_data)];
const _: [(); 8] = [(); core::mem::offset_of!(fts_upgrade, module_info)];
const _: [(); 16] = [(); core::mem::offset_of!(fts_upgrade, func)];
const _: [(); 24] = [(); core::mem::offset_of!(fts_upgrade, setting_nf)];
const _: [(); 32] = [(); core::mem::offset_of!(fts_upgrade, module_id)];
const _: [(); 36] = [(); core::mem::offset_of!(fts_upgrade, fw_from_request)];
const _: [(); 40] = [(); core::mem::offset_of!(fts_upgrade, fw)];
const _: [(); 48] = [(); core::mem::offset_of!(fts_upgrade, fw_length)];
const _: [(); 56] = [(); core::mem::offset_of!(fts_upgrade, lic)];
const _: [(); 64] = [(); core::mem::offset_of!(fts_upgrade, lic_length)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ftxxxx_proc {
    pub proc_entry: *mut proc_dir_entry, // offset=0
    pub opmode: u8, // offset=8
    pub cmd_len: u8, // offset=9
    pub cmd: [u8; 16], // offset=10
    _pad_0: [u8; 6],
}
unsafe impl Sync for ftxxxx_proc {}
const _: [(); 32] = [(); core::mem::size_of::<ftxxxx_proc>()];
const _: [(); 8] = [(); core::mem::align_of::<ftxxxx_proc>()];
const _: [(); 0] = [(); core::mem::offset_of!(ftxxxx_proc, proc_entry)];
const _: [(); 8] = [(); core::mem::offset_of!(ftxxxx_proc, opmode)];
const _: [(); 9] = [(); core::mem::offset_of!(ftxxxx_proc, cmd_len)];
const _: [(); 10] = [(); core::mem::offset_of!(ftxxxx_proc, cmd)];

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

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_dev {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 16],
    pub id: input_id, // offset=24
    pub propbit: [u64; 1], // offset=32
    pub evbit: [u64; 1], // offset=40
    pub keybit: [u64; 12], // offset=48
    _pad_1: [u8; 360],
    pub mutex: mutex, // offset=504
    _pad_2: [u8; 8],
    pub dev: device, // offset=536
    _pad_3: [u8; 88],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_dev, name)];
const _: [(); 24] = [(); core::mem::offset_of!(input_dev, id)];
const _: [(); 32] = [(); core::mem::offset_of!(input_dev, propbit)];
const _: [(); 40] = [(); core::mem::offset_of!(input_dev, evbit)];
const _: [(); 48] = [(); core::mem::offset_of!(input_dev, keybit)];
const _: [(); 504] = [(); core::mem::offset_of!(input_dev, mutex)];
const _: [(); 536] = [(); core::mem::offset_of!(input_dev, dev)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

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
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct panel_event_notification_data {
    _pad_0: [u8; 8],
    pub early_trigger: bool, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for panel_event_notification_data {}
const _: [(); 12] = [(); core::mem::size_of::<panel_event_notification_data>()];
const _: [(); 4] = [(); core::mem::align_of::<panel_event_notification_data>()];
const _: [(); 8] = [(); core::mem::offset_of!(panel_event_notification_data, early_trigger)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 16],
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 8],
    pub proc_write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_2: [u8; 48],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 32] = [(); core::mem::offset_of!(proc_ops, proc_write)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 8],
    pub length: i32, // offset=8
    _pad_1: [u8; 4],
    pub value: *mut core::ffi::c_void, // offset=16
    _pad_2: [u8; 80],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];
const _: [(); 8] = [(); core::mem::offset_of!(property, length)];
const _: [(); 16] = [(); core::mem::offset_of!(property, value)];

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

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_vendor_callback_ops {
    pub suspend: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub resume: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
    pub enable_touch_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=16
    pub irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=24
    pub get_irq_num: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=32
    pub set_irq_num: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=40
    pub pre_la_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=48
    pub post_la_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=56
    pub pre_la_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=64
    pub post_la_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=72
    pub pre_le_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=80
    pub post_le_tui_enable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=88
    pub pre_le_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=96
    pub post_le_tui_disable: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=104
}
unsafe impl Sync for qts_vendor_callback_ops {}
const _: [(); 112] = [(); core::mem::size_of::<qts_vendor_callback_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_vendor_callback_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_vendor_callback_ops, suspend)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_vendor_callback_ops, resume)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_vendor_callback_ops, enable_touch_irq)];
const _: [(); 24] = [(); core::mem::offset_of!(qts_vendor_callback_ops, irq_handler)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_vendor_callback_ops, get_irq_num)];
const _: [(); 40] = [(); core::mem::offset_of!(qts_vendor_callback_ops, set_irq_num)];
const _: [(); 48] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_la_tui_enable)];
const _: [(); 56] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_la_tui_enable)];
const _: [(); 64] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_la_tui_disable)];
const _: [(); 72] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_la_tui_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_le_tui_enable)];
const _: [(); 88] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_le_tui_enable)];
const _: [(); 96] = [(); core::mem::offset_of!(qts_vendor_callback_ops, pre_le_tui_disable)];
const _: [(); 104] = [(); core::mem::offset_of!(qts_vendor_callback_ops, post_le_tui_disable)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_vendor_data {
    pub client: *mut i2c_client, // offset=0
    pub spi: *mut spi_device, // offset=8
    pub vendor_data: *mut core::ffi::c_void, // offset=16
    _pad_0: [u8; 8],
    pub qts_vendor_ops: qts_vendor_callback_ops, // offset=32
    pub client_type: u32, // offset=144
    pub bus_type: u32, // offset=148
    pub schedule_suspend: bool, // offset=152
    pub schedule_resume: bool, // offset=153
    _pad_1: [u8; 14],
}
unsafe impl Sync for qts_vendor_data {}
const _: [(); 168] = [(); core::mem::size_of::<qts_vendor_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_vendor_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_vendor_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_vendor_data, spi)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_vendor_data, vendor_data)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_vendor_data, qts_vendor_ops)];
const _: [(); 144] = [(); core::mem::offset_of!(qts_vendor_data, client_type)];
const _: [(); 148] = [(); core::mem::offset_of!(qts_vendor_data, bus_type)];
const _: [(); 152] = [(); core::mem::offset_of!(qts_vendor_data, schedule_suspend)];
const _: [(); 153] = [(); core::mem::offset_of!(qts_vendor_data, schedule_resume)];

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

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rwreg_operation_t {
    pub r#type: i32, // offset=0
    pub reg: i32, // offset=4
    pub len: i32, // offset=8
    pub val: i32, // offset=12
    pub res: i32, // offset=16
    _pad_0: [u8; 4],
    pub opbuf: *mut u8, // offset=24
}
unsafe impl Sync for rwreg_operation_t {}
const _: [(); 32] = [(); core::mem::size_of::<rwreg_operation_t>()];
const _: [(); 8] = [(); core::mem::align_of::<rwreg_operation_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(rwreg_operation_t, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(rwreg_operation_t, reg)];
const _: [(); 8] = [(); core::mem::offset_of!(rwreg_operation_t, len)];
const _: [(); 12] = [(); core::mem::offset_of!(rwreg_operation_t, val)];
const _: [(); 16] = [(); core::mem::offset_of!(rwreg_operation_t, res)];
const _: [(); 24] = [(); core::mem::offset_of!(rwreg_operation_t, opbuf)];

// kernel-abi | clang sizeof=1008 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 8],
    pub max_speed_hz: u32, // offset=832
    pub bits_per_word: u8, // offset=836
    _pad_1: [u8; 3],
    pub mode: u32, // offset=840
    _pad_2: [u8; 164],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
const _: [(); 832] = [(); core::mem::offset_of!(spi_device, max_speed_hz)];
const _: [(); 836] = [(); core::mem::offset_of!(spi_device, bits_per_word)];
const _: [(); 840] = [(); core::mem::offset_of!(spi_device, mode)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device_id {
    pub name: [u8; 32], // offset=0
    pub driver_data: u64, // offset=32
}
unsafe impl Sync for spi_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<spi_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device_id, name)];
const _: [(); 32] = [(); core::mem::offset_of!(spi_device_id, driver_data)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_driver {
    pub id_table: *const spi_device_id, // offset=0
    pub probe: Option<unsafe extern "C" fn(*mut spi_device) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut spi_device)>, // offset=16
    _pad_0: [u8; 8],
    pub driver: device_driver, // offset=32
}
unsafe impl Sync for spi_driver {}
const _: [(); 184] = [(); core::mem::size_of::<spi_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_driver, id_table)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_driver, remove)];
const _: [(); 32] = [(); core::mem::offset_of!(spi_driver, driver)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spi_message {
    _pad_0: [u8; 112],
}
unsafe impl Sync for spi_message {}
const _: [(); 112] = [(); core::mem::size_of::<spi_message>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_message>()];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_transfer {
    pub tx_buf: *const core::ffi::c_void, // offset=0
    pub rx_buf: *mut core::ffi::c_void, // offset=8
    pub len: u32, // offset=16
    _pad_0: [u8; 116],
}
unsafe impl Sync for spi_transfer {}
const _: [(); 136] = [(); core::mem::size_of::<spi_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_transfer, tx_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_transfer, rx_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_transfer, len)];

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

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_event {
    pub x: i32, // offset=0
    pub y: i32, // offset=4
    pub p: i32, // offset=8
    pub flag: i32, // offset=12
    pub id: i32, // offset=16
    pub area: i32, // offset=20
}
unsafe impl Sync for ts_event {}
const _: [(); 24] = [(); core::mem::size_of::<ts_event>()];
const _: [(); 4] = [(); core::mem::align_of::<ts_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_event, x)];
const _: [(); 4] = [(); core::mem::offset_of!(ts_event, y)];
const _: [(); 8] = [(); core::mem::offset_of!(ts_event, p)];
const _: [(); 12] = [(); core::mem::offset_of!(ts_event, flag)];
const _: [(); 16] = [(); core::mem::offset_of!(ts_event, id)];
const _: [(); 20] = [(); core::mem::offset_of!(ts_event, area)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_ic_info {
    pub is_incell: bool, // offset=0
    pub hid_supported: bool, // offset=1
    _pad_0: [u8; 6],
    pub ids: ft_chip_t, // offset=8
}
unsafe impl Sync for ts_ic_info {}
const _: [(); 24] = [(); core::mem::size_of::<ts_ic_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ts_ic_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_ic_info, is_incell)];
const _: [(); 1] = [(); core::mem::offset_of!(ts_ic_info, hid_supported)];
const _: [(); 8] = [(); core::mem::offset_of!(ts_ic_info, ids)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct upgrade_func {
    pub ctype: [u64; 4], // offset=0
    pub fwveroff: u32, // offset=32
    pub fwcfgoff: u32, // offset=36
    pub appoff: u32, // offset=40
    pub licoff: u32, // offset=44
    pub paramcfgoff: u32, // offset=48
    pub paramcfgveroff: u32, // offset=52
    pub paramcfg2off: u32, // offset=56
    pub pram_ecc_check_mode: i32, // offset=60
    pub fw_ecc_check_mode: i32, // offset=64
    pub upgspec_version: i32, // offset=68
    pub new_return_value_from_ic: bool, // offset=72
    pub appoff_handle_in_ic: bool, // offset=73
    pub is_reset_register_BC: bool, // offset=74
    pub read_boot_id_need_reset: bool, // offset=75
    pub hid_supported: bool, // offset=76
    pub pramboot_supported: bool, // offset=77
    _pad_0: [u8; 2],
    pub pramboot: *mut u8, // offset=80
    pub pb_length: u32, // offset=88
    _pad_1: [u8; 4],
    pub init: Option<unsafe extern "C" fn(*mut u8, u32) -> i32>, // offset=96
    pub write_pramboot_private: Option<unsafe extern "C" fn() -> i32>, // offset=104
    pub upgrade: Option<unsafe extern "C" fn(*mut u8, u32) -> i32>, // offset=112
    pub get_hlic_ver: Option<unsafe extern "C" fn(*mut u8) -> i32>, // offset=120
    pub lic_upgrade: Option<unsafe extern "C" fn(*mut u8, u32) -> i32>, // offset=128
    pub param_upgrade: Option<unsafe extern "C" fn(*mut u8, u32) -> i32>, // offset=136
    pub force_upgrade: Option<unsafe extern "C" fn(*mut u8, u32) -> i32>, // offset=144
}
unsafe impl Sync for upgrade_func {}
const _: [(); 152] = [(); core::mem::size_of::<upgrade_func>()];
const _: [(); 8] = [(); core::mem::align_of::<upgrade_func>()];
const _: [(); 0] = [(); core::mem::offset_of!(upgrade_func, ctype)];
const _: [(); 32] = [(); core::mem::offset_of!(upgrade_func, fwveroff)];
const _: [(); 36] = [(); core::mem::offset_of!(upgrade_func, fwcfgoff)];
const _: [(); 40] = [(); core::mem::offset_of!(upgrade_func, appoff)];
const _: [(); 44] = [(); core::mem::offset_of!(upgrade_func, licoff)];
const _: [(); 48] = [(); core::mem::offset_of!(upgrade_func, paramcfgoff)];
const _: [(); 52] = [(); core::mem::offset_of!(upgrade_func, paramcfgveroff)];
const _: [(); 56] = [(); core::mem::offset_of!(upgrade_func, paramcfg2off)];
const _: [(); 60] = [(); core::mem::offset_of!(upgrade_func, pram_ecc_check_mode)];
const _: [(); 64] = [(); core::mem::offset_of!(upgrade_func, fw_ecc_check_mode)];
const _: [(); 68] = [(); core::mem::offset_of!(upgrade_func, upgspec_version)];
const _: [(); 72] = [(); core::mem::offset_of!(upgrade_func, new_return_value_from_ic)];
const _: [(); 73] = [(); core::mem::offset_of!(upgrade_func, appoff_handle_in_ic)];
const _: [(); 74] = [(); core::mem::offset_of!(upgrade_func, is_reset_register_BC)];
const _: [(); 75] = [(); core::mem::offset_of!(upgrade_func, read_boot_id_need_reset)];
const _: [(); 76] = [(); core::mem::offset_of!(upgrade_func, hid_supported)];
const _: [(); 77] = [(); core::mem::offset_of!(upgrade_func, pramboot_supported)];
const _: [(); 80] = [(); core::mem::offset_of!(upgrade_func, pramboot)];
const _: [(); 88] = [(); core::mem::offset_of!(upgrade_func, pb_length)];
const _: [(); 96] = [(); core::mem::offset_of!(upgrade_func, init)];
const _: [(); 104] = [(); core::mem::offset_of!(upgrade_func, write_pramboot_private)];
const _: [(); 112] = [(); core::mem::offset_of!(upgrade_func, upgrade)];
const _: [(); 120] = [(); core::mem::offset_of!(upgrade_func, get_hlic_ver)];
const _: [(); 128] = [(); core::mem::offset_of!(upgrade_func, lic_upgrade)];
const _: [(); 136] = [(); core::mem::offset_of!(upgrade_func, param_upgrade)];
const _: [(); 144] = [(); core::mem::offset_of!(upgrade_func, force_upgrade)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct upgrade_module {
    pub id: i32, // offset=0
    pub vendor_name: [u8; 16], // offset=4
    _pad_0: [u8; 4],
    pub fw_file: *mut u8, // offset=24
    pub fw_len: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for upgrade_module {}
const _: [(); 40] = [(); core::mem::size_of::<upgrade_module>()];
const _: [(); 8] = [(); core::mem::align_of::<upgrade_module>()];
const _: [(); 0] = [(); core::mem::offset_of!(upgrade_module, id)];
const _: [(); 4] = [(); core::mem::offset_of!(upgrade_module, vendor_name)];
const _: [(); 24] = [(); core::mem::offset_of!(upgrade_module, fw_file)];
const _: [(); 32] = [(); core::mem::offset_of!(upgrade_module, fw_len)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct upgrade_setting_nf {
    pub rom_idh: u8, // offset=0
    pub rom_idl: u8, // offset=1
    pub reserved: u16, // offset=2
    pub app2_offset: u32, // offset=4
    pub ecclen_max: u32, // offset=8
    pub eccok_val: u8, // offset=12
    pub upgsts_boot: u8, // offset=13
    pub delay_init: u8, // offset=14
    pub spi_pe: bool, // offset=15
    pub half_length: bool, // offset=16
    pub fd_check: bool, // offset=17
    pub drwr_support: bool, // offset=18
    _pad_0: [u8; 1],
}
unsafe impl Sync for upgrade_setting_nf {}
const _: [(); 20] = [(); core::mem::size_of::<upgrade_setting_nf>()];
const _: [(); 4] = [(); core::mem::align_of::<upgrade_setting_nf>()];
const _: [(); 0] = [(); core::mem::offset_of!(upgrade_setting_nf, rom_idh)];
const _: [(); 1] = [(); core::mem::offset_of!(upgrade_setting_nf, rom_idl)];
const _: [(); 2] = [(); core::mem::offset_of!(upgrade_setting_nf, reserved)];
const _: [(); 4] = [(); core::mem::offset_of!(upgrade_setting_nf, app2_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(upgrade_setting_nf, ecclen_max)];
const _: [(); 12] = [(); core::mem::offset_of!(upgrade_setting_nf, eccok_val)];
const _: [(); 13] = [(); core::mem::offset_of!(upgrade_setting_nf, upgsts_boot)];
const _: [(); 14] = [(); core::mem::offset_of!(upgrade_setting_nf, delay_init)];
const _: [(); 15] = [(); core::mem::offset_of!(upgrade_setting_nf, spi_pe)];
const _: [(); 16] = [(); core::mem::offset_of!(upgrade_setting_nf, half_length)];
const _: [(); 17] = [(); core::mem::offset_of!(upgrade_setting_nf, fd_check)];
const _: [(); 18] = [(); core::mem::offset_of!(upgrade_setting_nf, drwr_support)];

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

