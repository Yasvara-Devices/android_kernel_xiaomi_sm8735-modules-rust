// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum brl_request_code
pub const BRL_REQUEST_CODE_CONFIG: u32 = 1 as u32;
pub const BRL_REQUEST_CODE_REF_ERR: u32 = 2 as u32;
pub const BRL_REQUEST_CODE_RESET: u32 = 3 as u32;
pub const BRL_REQUEST_CODE_CLOCK: u32 = 4 as u32;

// enum compare_status
pub const COMPARE_EQUAL: u32 = 0 as u32;
pub const COMPARE_NOCODE: u32 = 1 as u32;
pub const COMPARE_PIDMISMATCH: u32 = 2 as u32;
pub const COMPARE_FW_NOTEQUAL: u32 = 3 as u32;
pub const COMPARE_CFG_NOTEQUAL: u32 = 4 as u32;

// enum goodix_ext_priority
pub const EXTMOD_PRIO_RESERVED: u32 = 0 as u32;
pub const EXTMOD_PRIO_FWUPDATE: u32 = 1 as u32;
pub const EXTMOD_PRIO_GESTURE: u32 = 2 as u32;
pub const EXTMOD_PRIO_HOTKNOT: u32 = 3 as u32;
pub const EXTMOD_PRIO_DBGTOOL: u32 = 4 as u32;
pub const EXTMOD_PRIO_DEFAULT: u32 = 5 as u32;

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

// enum ts_event_type
pub const EVENT_INVALID: u32 = 0 as u32;
pub const EVENT_TOUCH: u32 = 1 as u32;
pub const EVENT_PEN: u32 = 2 as u32;
pub const EVENT_REQUEST: u32 = 4 as u32;
pub const EVENT_GESTURE: u32 = 8 as u32;

// enum ts_notify_event
pub const NOTIFY_FWUPDATE_START: u32 = 0 as u32;
pub const NOTIFY_FWUPDATE_FAILED: u32 = 1 as u32;
pub const NOTIFY_FWUPDATE_SUCCESS: u32 = 2 as u32;
pub const NOTIFY_SUSPEND: u32 = 3 as u32;
pub const NOTIFY_RESUME: u32 = 4 as u32;
pub const NOTIFY_ESD_OFF: u32 = 5 as u32;
pub const NOTIFY_ESD_ON: u32 = 6 as u32;
pub const NOTIFY_CFG_BIN_FAILED: u32 = 7 as u32;
pub const NOTIFY_CFG_BIN_SUCCESS: u32 = 8 as u32;

// enum update_status
pub const UPSTA_NOTWORK: u32 = 0 as u32;
pub const UPSTA_PREPARING: u32 = 1 as u32;
pub const UPSTA_UPDATING: u32 = 2 as u32;
pub const UPSTA_SUCCESS: u32 = 3 as u32;
pub const UPSTA_FAILED: u32 = 4 as u32;

// module-local | clang sizeof=64 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_4cf18ad675c6 {
    pub buf: [u8; 64],
    pub _kforge_size_pad: [u8; 64],
}
unsafe impl Sync for __anon_rec_4cf18ad675c6 {}
impl __anon_rec_4cf18ad675c6 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cfg_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cfg_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cfg_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
}
const _: [(); 64] = [(); core::mem::size_of::<__anon_rec_4cf18ad675c6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4cf18ad675c6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_64134ba7f664 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_64134ba7f664 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_64134ba7f664>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_64134ba7f664>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_64134bd11a26 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_64134bd11a26 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_64134bd11a26>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_64134bd11a26>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81a4d552b054 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81a4d552b054 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81a4d552b054>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81a4d552b054>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81a4d563595e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81a4d563595e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81a4d563595e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81a4d563595e>()];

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
pub struct __anon_rec_94e17ecc31d0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_94e17ecc31d0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_94e17ecc31d0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_94e17ecc31d0>()];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ad719d67deca {
    pub buf: [u8; 16],
    pub cmd: u8,
    pub len: u8,
    pub data: [u8; 10],
    pub state: u8,
    pub ack: u8,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_ad719d67deca {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_ad719d67deca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ad719d67deca>()];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b434b74740be {
    pub buf: [u8; 16],
    pub ack: u8,
    pub status: u8,
    pub len: u8,
    pub cmd: u8,
    pub fw_type: u8,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_b434b74740be {}
impl __anon_rec_b434b74740be {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_b434b74740be>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b434b74740be>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d51378f2d05d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d51378f2d05d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d51378f2d05d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d51378f2d05d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d51378f73c0b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d51378f73c0b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d51378f73c0b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d51378f73c0b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d51378ff0db9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d51378ff0db9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d51378ff0db9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d51378ff0db9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d51379037967 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d51379037967 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d51379037967>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d51379037967>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d51379142271 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d51379142271 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d51379142271>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d51379142271>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fe137cc9ecc0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fe137cc9ecc0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fe137cc9ecc0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fe137cc9ecc0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fe137cd1be6e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fe137cd1be6e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fe137cd1be6e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fe137cd1be6e>()];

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

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bin_attribute {
    pub attr: attribute, // offset=0
    pub size: u64, // offset=16
    _pad_0: [u8; 24],
    pub write: Option<unsafe extern "C" fn(*mut file, *mut kobject, *const bin_attribute, *mut u8, i64, u64) -> i64>, // offset=48
    _pad_1: [u8; 16],
}
unsafe impl Sync for bin_attribute {}
const _: [(); 72] = [(); core::mem::size_of::<bin_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<bin_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(bin_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(bin_attribute, size)];
const _: [(); 48] = [(); core::mem::offset_of!(bin_attribute, write)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct blocking_notifier_head {
    pub rwsem: rw_semaphore, // offset=0
    pub head: *mut notifier_block, // offset=32
}
unsafe impl Sync for blocking_notifier_head {}
const _: [(); 40] = [(); core::mem::size_of::<blocking_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<blocking_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(blocking_notifier_head, rwsem)];
const _: [(); 32] = [(); core::mem::offset_of!(blocking_notifier_head, head)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct config_data {
    pub data: *mut u8, // offset=0
    pub size: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for config_data {}
const _: [(); 16] = [(); core::mem::size_of::<config_data>()];
const _: [(); 8] = [(); core::mem::align_of::<config_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(config_data, data)];
const _: [(); 8] = [(); core::mem::offset_of!(config_data, size)];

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
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 40],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_1: [u8; 592],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_3: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
const _: [(); 776] = [(); core::mem::offset_of!(device, release)];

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
    _pad_0: [u8; 72],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_1: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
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

// module-local | clang sizeof=1184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware_data {
    pub fw_summary: firmware_summary, // offset=0
    _pad_0: [u8; 6],
    pub firmware: *const firmware, // offset=1168
    pub fw_sysfs: *mut firmware, // offset=1176
}
unsafe impl Sync for firmware_data {}
const _: [(); 1184] = [(); core::mem::size_of::<firmware_data>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware_data, fw_summary)];
const _: [(); 1168] = [(); core::mem::offset_of!(firmware_data, firmware)];
const _: [(); 1176] = [(); core::mem::offset_of!(firmware_data, fw_sysfs)];

// module-local | clang sizeof=1162 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware_summary {
    _pad_0: [u8; 8],
    pub hw_pid: [u8; 6], // offset=8
    pub hw_vid: [u8; 3], // offset=14
    pub fw_pid: [u8; 8], // offset=17
    pub fw_vid: [u8; 4], // offset=25
    pub subsys_num: u8, // offset=29
    pub chip_type: u8, // offset=30
    pub protocol_ver: u8, // offset=31
    pub bus_type: u8, // offset=32
    pub flash_protect: u8, // offset=33
    _pad_1: [u8; 1128],
}
unsafe impl Sync for firmware_summary {}
impl firmware_summary {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_checksum(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(4) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_checksum(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_checksum(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_size(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_size(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_size(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_subsys(this: *mut Self) -> *mut [fw_subsys_info; 47] {
        (this as *mut u8).add(34) as *mut [fw_subsys_info; 47]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_subsys(this: *const Self) -> [fw_subsys_info; 47] {
        core::ptr::read_unaligned((this as *const u8).add(34) as *const [fw_subsys_info; 47])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_subsys(this: *mut Self, __val: [fw_subsys_info; 47]) {
        core::ptr::write_unaligned((this as *mut u8).add(34) as *mut [fw_subsys_info; 47], __val);
    }
}
const _: [(); 1162] = [(); core::mem::size_of::<firmware_summary>()];
const _: [(); 1] = [(); core::mem::align_of::<firmware_summary>()];
const _: [(); 8] = [(); core::mem::offset_of!(firmware_summary, hw_pid)];
const _: [(); 14] = [(); core::mem::offset_of!(firmware_summary, hw_vid)];
const _: [(); 17] = [(); core::mem::offset_of!(firmware_summary, fw_pid)];
const _: [(); 25] = [(); core::mem::offset_of!(firmware_summary, fw_vid)];
const _: [(); 29] = [(); core::mem::offset_of!(firmware_summary, subsys_num)];
const _: [(); 30] = [(); core::mem::offset_of!(firmware_summary, chip_type)];
const _: [(); 31] = [(); core::mem::offset_of!(firmware_summary, protocol_ver)];
const _: [(); 32] = [(); core::mem::offset_of!(firmware_summary, bus_type)];
const _: [(); 33] = [(); core::mem::offset_of!(firmware_summary, flash_protect)];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct frame_head {
    pub sync: u8, // offset=0
    _pad_0: [u8; 10],
    pub touch_pack_index: u8, // offset=11
    pub stylus_pack_index: u8, // offset=12
    pub res: u8, // offset=13
    _pad_1: [u8; 2],
}
unsafe impl Sync for frame_head {}
impl frame_head {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_checksum(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(14) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_checksum(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(14) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_checksum(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(14) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cur_frame_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(3) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cur_frame_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(3) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cur_frame_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(3) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_data_en(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(7) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_data_en(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(7) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_data_en(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(7) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_frame_index(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(1) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_frame_index(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(1) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_frame_index(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(1) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_next_frame_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(5) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_next_frame_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(5) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_next_frame_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(5) as *mut u16, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<frame_head>()];
const _: [(); 1] = [(); core::mem::align_of::<frame_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(frame_head, sync)];
const _: [(); 11] = [(); core::mem::offset_of!(frame_head, touch_pack_index)];
const _: [(); 12] = [(); core::mem::offset_of!(frame_head, stylus_pack_index)];
const _: [(); 13] = [(); core::mem::offset_of!(frame_head, res)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_subsys_info {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 3],
    pub size: u32, // offset=4
    pub flash_addr: u32, // offset=8
    _pad_1: [u8; 4],
    pub data: *const u8, // offset=16
}
unsafe impl Sync for fw_subsys_info {}
const _: [(); 24] = [(); core::mem::size_of::<fw_subsys_info>()];
const _: [(); 8] = [(); core::mem::align_of::<fw_subsys_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fw_subsys_info, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(fw_subsys_info, size)];
const _: [(); 8] = [(); core::mem::offset_of!(fw_subsys_info, flash_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(fw_subsys_info, data)];

// module-local | clang sizeof=1360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_update_ctrl {
    pub mutex: mutex, // offset=0
    pub initialized: i32, // offset=24
    pub fw_name: [u8; 32], // offset=28
    pub mode: i32, // offset=60
    pub status: u32, // offset=64
    pub spend_time: i32, // offset=68
    pub fw_data: firmware_data, // offset=72
    pub ic_config: *mut goodix_ic_config, // offset=1256
    pub core_data: *mut goodix_ts_core, // offset=1264
    pub update_info: *mut update_info_t, // offset=1272
    pub attr_fwimage: bin_attribute, // offset=1280
    pub kobj: *mut kobject, // offset=1352
}
unsafe impl Sync for fw_update_ctrl {}
const _: [(); 1360] = [(); core::mem::size_of::<fw_update_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<fw_update_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(fw_update_ctrl, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(fw_update_ctrl, initialized)];
const _: [(); 28] = [(); core::mem::offset_of!(fw_update_ctrl, fw_name)];
const _: [(); 60] = [(); core::mem::offset_of!(fw_update_ctrl, mode)];
const _: [(); 64] = [(); core::mem::offset_of!(fw_update_ctrl, status)];
const _: [(); 68] = [(); core::mem::offset_of!(fw_update_ctrl, spend_time)];
const _: [(); 72] = [(); core::mem::offset_of!(fw_update_ctrl, fw_data)];
const _: [(); 1256] = [(); core::mem::offset_of!(fw_update_ctrl, ic_config)];
const _: [(); 1264] = [(); core::mem::offset_of!(fw_update_ctrl, core_data)];
const _: [(); 1272] = [(); core::mem::offset_of!(fw_update_ctrl, update_info)];
const _: [(); 1280] = [(); core::mem::offset_of!(fw_update_ctrl, attr_fwimage)];
const _: [(); 1352] = [(); core::mem::offset_of!(fw_update_ctrl, kobj)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gesture_module {
    pub registered: atomic_t, // offset=0
    _pad_0: [u8; 4],
    pub ts_core: *mut goodix_ts_core, // offset=8
    pub module: goodix_ext_module, // offset=16
}
unsafe impl Sync for gesture_module {}
const _: [(); 160] = [(); core::mem::size_of::<gesture_module>()];
const _: [(); 8] = [(); core::mem::align_of::<gesture_module>()];
const _: [(); 0] = [(); core::mem::offset_of!(gesture_module, registered)];
const _: [(); 8] = [(); core::mem::offset_of!(gesture_module, ts_core)];
const _: [(); 16] = [(); core::mem::offset_of!(gesture_module, module)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_bus_interface {
    pub bus_type: i32, // offset=0
    pub ic_type: i32, // offset=4
    pub dev: *mut device, // offset=8
    pub read: Option<unsafe extern "C" fn(*mut device, u32, *mut u8, u32) -> i32>, // offset=16
    pub write: Option<unsafe extern "C" fn(*mut device, u32, *mut u8, u32) -> i32>, // offset=24
}
unsafe impl Sync for goodix_bus_interface {}
const _: [(); 32] = [(); core::mem::size_of::<goodix_bus_interface>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_bus_interface>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_bus_interface, bus_type)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_bus_interface, ic_type)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_bus_interface, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_bus_interface, read)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_bus_interface, write)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_bin {
    pub bin_data: *mut u8, // offset=0
    pub bin_data_len: u32, // offset=8
    pub head: goodix_cfg_bin_head, // offset=12
    _pad_0: [u8; 2],
    pub cfg_pkgs: *mut goodix_cfg_package, // offset=24
}
unsafe impl Sync for goodix_cfg_bin {}
const _: [(); 32] = [(); core::mem::size_of::<goodix_cfg_bin>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_cfg_bin>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_cfg_bin, bin_data)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_cfg_bin, bin_data_len)];
const _: [(); 12] = [(); core::mem::offset_of!(goodix_cfg_bin, head)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_cfg_bin, cfg_pkgs)];

// module-local | clang sizeof=10 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_bin_head {
    _pad_0: [u8; 4],
    pub checksum: u8, // offset=4
    pub bin_version: [u8; 4], // offset=5
    pub pkg_num: u8, // offset=9
}
unsafe impl Sync for goodix_cfg_bin_head {}
impl goodix_cfg_bin_head {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_bin_len(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_bin_len(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_bin_len(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
}
const _: [(); 10] = [(); core::mem::size_of::<goodix_cfg_bin_head>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_cfg_bin_head>()];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_cfg_bin_head, checksum)];
const _: [(); 5] = [(); core::mem::offset_of!(goodix_cfg_bin_head, bin_version)];
const _: [(); 9] = [(); core::mem::offset_of!(goodix_cfg_bin_head, pkg_num)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_package {
    pub cnst_info: goodix_cfg_pkg_const_info, // offset=0
    pub reg_info: goodix_cfg_pkg_reg_info, // offset=56
    _pad_0: [u8; 7],
    pub cfg: *const u8, // offset=128
    pub pkg_len: u32, // offset=136
    _pad_1: [u8; 4],
}
unsafe impl Sync for goodix_cfg_package {}
const _: [(); 144] = [(); core::mem::size_of::<goodix_cfg_package>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_cfg_package>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_cfg_package, cnst_info)];
const _: [(); 56] = [(); core::mem::offset_of!(goodix_cfg_package, reg_info)];
const _: [(); 128] = [(); core::mem::offset_of!(goodix_cfg_package, cfg)];
const _: [(); 136] = [(); core::mem::offset_of!(goodix_cfg_package, pkg_len)];

// module-local | clang sizeof=56 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_pkg_const_info {
    _pad_0: [u8; 4],
    pub ic_type: [u8; 15], // offset=4
    pub cfg_type: u8, // offset=19
    pub sensor_id: u8, // offset=20
    pub hw_pid: [u8; 8], // offset=21
    pub hw_vid: [u8; 8], // offset=29
    pub fw_mask: [u8; 9], // offset=37
    pub fw_patch: [u8; 4], // offset=46
    _pad_1: [u8; 6],
}
unsafe impl Sync for goodix_cfg_pkg_const_info {}
impl goodix_cfg_pkg_const_info {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_pkg_len(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_pkg_len(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_pkg_len(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_trigger_offset(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(54) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_trigger_offset(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(54) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_trigger_offset(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(54) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_x_res_offset(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(50) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_x_res_offset(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(50) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_x_res_offset(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(50) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_y_res_offset(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(52) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_y_res_offset(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(52) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_y_res_offset(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(52) as *mut u16, __val);
    }
}
const _: [(); 56] = [(); core::mem::size_of::<goodix_cfg_pkg_const_info>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_cfg_pkg_const_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, ic_type)];
const _: [(); 19] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, cfg_type)];
const _: [(); 20] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, sensor_id)];
const _: [(); 21] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, hw_pid)];
const _: [(); 29] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, hw_vid)];
const _: [(); 37] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, fw_mask)];
const _: [(); 46] = [(); core::mem::offset_of!(goodix_cfg_pkg_const_info, fw_patch)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_pkg_reg {
    _pad_0: [u8; 2],
    pub reserved1: u8, // offset=2
    pub reserved2: u8, // offset=3
}
unsafe impl Sync for goodix_cfg_pkg_reg {}
impl goodix_cfg_pkg_reg {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_addr(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_addr(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_addr(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
}
const _: [(); 4] = [(); core::mem::size_of::<goodix_cfg_pkg_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_cfg_pkg_reg>()];
const _: [(); 2] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg, reserved1)];
const _: [(); 3] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg, reserved2)];

// module-local | clang sizeof=65 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_cfg_pkg_reg_info {
    pub cfg_send_flag: goodix_cfg_pkg_reg, // offset=0
    pub version_base: goodix_cfg_pkg_reg, // offset=4
    pub pid: goodix_cfg_pkg_reg, // offset=8
    pub vid: goodix_cfg_pkg_reg, // offset=12
    pub sensor_id: goodix_cfg_pkg_reg, // offset=16
    pub fw_mask: goodix_cfg_pkg_reg, // offset=20
    pub fw_status: goodix_cfg_pkg_reg, // offset=24
    pub cfg_addr: goodix_cfg_pkg_reg, // offset=28
    pub esd: goodix_cfg_pkg_reg, // offset=32
    pub command: goodix_cfg_pkg_reg, // offset=36
    pub coor: goodix_cfg_pkg_reg, // offset=40
    pub gesture: goodix_cfg_pkg_reg, // offset=44
    pub fw_request: goodix_cfg_pkg_reg, // offset=48
    pub proximity: goodix_cfg_pkg_reg, // offset=52
    pub reserved: [u8; 9], // offset=56
}
unsafe impl Sync for goodix_cfg_pkg_reg_info {}
const _: [(); 65] = [(); core::mem::size_of::<goodix_cfg_pkg_reg_info>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_cfg_pkg_reg_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, cfg_send_flag)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, version_base)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, pid)];
const _: [(); 12] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, vid)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, sensor_id)];
const _: [(); 20] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, fw_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, fw_status)];
const _: [(); 28] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, cfg_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, esd)];
const _: [(); 36] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, command)];
const _: [(); 40] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, coor)];
const _: [(); 44] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, gesture)];
const _: [(); 48] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, fw_request)];
const _: [(); 52] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, proximity)];
const _: [(); 56] = [(); core::mem::offset_of!(goodix_cfg_pkg_reg_info, reserved)];

// module-local | clang sizeof=64 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_config_head {
    pub buf: [u8; 64], // offset=0
}
unsafe impl Sync for goodix_config_head {}
impl goodix_config_head {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cfg_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(59) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cfg_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(59) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cfg_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(59) as *mut u16, __val);
    }
}
const _: [(); 64] = [(); core::mem::size_of::<goodix_config_head>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_config_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_config_head, buf)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ext_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut goodix_ext_module, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut goodix_ext_module, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for goodix_ext_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<goodix_ext_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ext_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ext_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ext_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_ext_attribute, store)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ext_module {
    pub list: list_head, // offset=0
    pub name: *mut u8, // offset=16
    pub priority: u32, // offset=24
    _pad_0: [u8; 4],
    pub funcs: *const goodix_ext_module_funcs, // offset=32
    pub priv_data: *mut core::ffi::c_void, // offset=40
    pub kobj: kobject, // offset=48
    pub work: work_struct, // offset=112
}
unsafe impl Sync for goodix_ext_module {}
const _: [(); 144] = [(); core::mem::size_of::<goodix_ext_module>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ext_module>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ext_module, list)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ext_module, name)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_ext_module, priority)];
const _: [(); 32] = [(); core::mem::offset_of!(goodix_ext_module, funcs)];
const _: [(); 40] = [(); core::mem::offset_of!(goodix_ext_module, priv_data)];
const _: [(); 48] = [(); core::mem::offset_of!(goodix_ext_module, kobj)];
const _: [(); 112] = [(); core::mem::offset_of!(goodix_ext_module, work)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ext_module_funcs {
    pub init: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=0
    pub exit: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=8
    pub before_reset: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=16
    pub after_reset: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=24
    pub before_suspend: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=32
    pub after_suspend: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=40
    pub before_resume: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=48
    pub after_resume: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=56
    pub irq_event: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ext_module) -> i32>, // offset=64
}
unsafe impl Sync for goodix_ext_module_funcs {}
const _: [(); 72] = [(); core::mem::size_of::<goodix_ext_module_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ext_module_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ext_module_funcs, init)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ext_module_funcs, exit)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ext_module_funcs, before_reset)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_ext_module_funcs, after_reset)];
const _: [(); 32] = [(); core::mem::offset_of!(goodix_ext_module_funcs, before_suspend)];
const _: [(); 40] = [(); core::mem::offset_of!(goodix_ext_module_funcs, after_suspend)];
const _: [(); 48] = [(); core::mem::offset_of!(goodix_ext_module_funcs, before_resume)];
const _: [(); 56] = [(); core::mem::offset_of!(goodix_ext_module_funcs, after_resume)];
const _: [(); 64] = [(); core::mem::offset_of!(goodix_ext_module_funcs, irq_event)];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_flash_cmd {
    pub buf: [u8; 16], // offset=0
}
unsafe impl Sync for goodix_flash_cmd {}
impl goodix_flash_cmd {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ack(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(1) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ack(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(1) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ack(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(1) as *mut u8, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cmd(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(3) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cmd(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(3) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cmd(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(3) as *mut u8, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(7) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(7) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(7) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(5) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(5) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(5) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_type(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(4) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_type(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_type(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u8, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_len(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(2) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_len(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(2) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_len(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(2) as *mut u8, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_status(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(0) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_status(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_status(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u8, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<goodix_flash_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_flash_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_flash_cmd, buf)];

// module-local | clang sizeof=28 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_fw_version {
    pub rom_pid: [u8; 6], // offset=0
    pub rom_vid: [u8; 3], // offset=6
    pub rom_vid_reserved: u8, // offset=9
    pub patch_pid: [u8; 8], // offset=10
    pub patch_vid: [u8; 4], // offset=18
    pub patch_vid_reserved: u8, // offset=22
    pub sensor_id: u8, // offset=23
    pub reserved: [u8; 2], // offset=24
    _pad_0: [u8; 2],
}
unsafe impl Sync for goodix_fw_version {}
impl goodix_fw_version {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_checksum(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(26) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_checksum(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(26) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_checksum(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(26) as *mut u16, __val);
    }
}
const _: [(); 28] = [(); core::mem::size_of::<goodix_fw_version>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_fw_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_fw_version, rom_pid)];
const _: [(); 6] = [(); core::mem::offset_of!(goodix_fw_version, rom_vid)];
const _: [(); 9] = [(); core::mem::offset_of!(goodix_fw_version, rom_vid_reserved)];
const _: [(); 10] = [(); core::mem::offset_of!(goodix_fw_version, patch_pid)];
const _: [(); 18] = [(); core::mem::offset_of!(goodix_fw_version, patch_vid)];
const _: [(); 22] = [(); core::mem::offset_of!(goodix_fw_version, patch_vid_reserved)];
const _: [(); 23] = [(); core::mem::offset_of!(goodix_fw_version, sensor_id)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_fw_version, reserved)];

// module-local | clang sizeof=4100 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_config {
    pub len: i32, // offset=0
    pub data: [u8; 4096], // offset=4
}
unsafe impl Sync for goodix_ic_config {}
const _: [(); 4100] = [(); core::mem::size_of::<goodix_ic_config>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_ic_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ic_config, len)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ic_config, data)];

// module-local | clang sizeof=231 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_info {
    _pad_0: [u8; 2],
    pub version: goodix_ic_info_version, // offset=2
    pub feature: goodix_ic_info_feature, // offset=18
    pub parm: goodix_ic_info_param, // offset=28
    pub misc: goodix_ic_info_misc, // offset=117
}
unsafe impl Sync for goodix_ic_info {}
impl goodix_ic_info {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_length(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_length(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_length(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
}
const _: [(); 231] = [(); core::mem::size_of::<goodix_ic_info>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ic_info>()];
const _: [(); 2] = [(); core::mem::offset_of!(goodix_ic_info, version)];
const _: [(); 18] = [(); core::mem::offset_of!(goodix_ic_info, feature)];
const _: [(); 28] = [(); core::mem::offset_of!(goodix_ic_info, parm)];
const _: [(); 117] = [(); core::mem::offset_of!(goodix_ic_info, misc)];

// module-local | clang sizeof=10 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_info_feature {
    _pad_0: [u8; 10],
}
unsafe impl Sync for goodix_ic_info_feature {}
impl goodix_ic_info_feature {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_calibration_feature(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(2) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_calibration_feature(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(2) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_calibration_feature(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(2) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_freqhop_feature(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(0) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_freqhop_feature(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_freqhop_feature(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_gesture_feature(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(4) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_gesture_feature(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_gesture_feature(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_side_touch_feature(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(6) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_side_touch_feature(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(6) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_side_touch_feature(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(6) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus_feature(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(8) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus_feature(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus_feature(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut u16, __val);
    }
}
const _: [(); 10] = [(); core::mem::size_of::<goodix_ic_info_feature>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ic_info_feature>()];

// module-local | clang sizeof=114 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_info_misc {
    _pad_0: [u8; 34],
    pub pack_max_num: u8, // offset=34
    pub pack_compress_version: u8, // offset=35
    _pad_1: [u8; 78],
}
unsafe impl Sync for goodix_ic_info_misc {}
impl goodix_ic_info_misc {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cmd_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cmd_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cmd_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cmd_max_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(4) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cmd_max_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cmd_max_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cmd_reply_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(6) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cmd_reply_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(6) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cmd_reply_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(6) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_cmd_reply_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(10) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_cmd_reply_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(10) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_cmd_reply_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(10) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_esd_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(110) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_esd_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(110) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_esd_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(110) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_frame_data_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(24) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_frame_data_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(24) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_frame_data_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(24) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_frame_data_head_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(28) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_frame_data_head_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(28) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_frame_data_head_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(28) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_attr_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(30) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_attr_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(30) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_attr_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(30) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_buffer_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(18) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_buffer_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(18) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_buffer_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(18) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_buffer_max_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(22) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_buffer_max_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(22) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_buffer_max_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(22) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_log_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(32) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_log_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(32) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_log_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(32) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_state_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(12) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_state_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(12) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_state_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(12) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_fw_state_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(16) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_fw_state_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(16) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_fw_state_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(16) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_im_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(88) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_im_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(88) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_im_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(88) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_im_readata_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(92) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_im_readata_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(92) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_im_readata_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(92) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_iq_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(80) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_iq_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(80) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_iq_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(80) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_iq_refdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(84) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_iq_refdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(84) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_iq_refdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(84) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_diffdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(60) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_diffdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(60) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_diffdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(60) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(56) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(56) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(56) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_refdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(64) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_refdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(64) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_refdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(64) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_struct_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(38) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_struct_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(38) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_struct_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(38) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_noise_data_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(106) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_noise_data_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(106) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_noise_data_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(106) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_noise_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(94) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_noise_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(94) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_noise_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(94) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_noise_rawdata_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(98) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_noise_rawdata_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(98) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_noise_rawdata_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(98) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_noise_struct_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(42) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_noise_struct_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(42) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_noise_struct_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(42) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_point_struct_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(50) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_point_struct_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(50) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_point_struct_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(50) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_reserved1(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(52) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_reserved1(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(52) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_reserved1(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(52) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_reserved2(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(54) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_reserved2(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(54) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_reserved2(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(54) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_diffdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(72) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_diffdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(72) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_diffdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(72) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(68) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(68) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(68) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_refdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(76) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_refdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(76) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_refdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(76) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_struct_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(40) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_struct_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(40) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_struct_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(40) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus_rawdata_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(100) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus_rawdata_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(100) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus_rawdata_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(100) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus_rawdata_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(104) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus_rawdata_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(104) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus_rawdata_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(104) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus_struct_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(36) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus_struct_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(36) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus_struct_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(36) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_touch_data_addr(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(44) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_touch_data_addr(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(44) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_touch_data_addr(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(44) as *mut u32, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_touch_data_head_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(48) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_touch_data_head_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(48) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_touch_data_head_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(48) as *mut u16, __val);
    }
}
const _: [(); 114] = [(); core::mem::size_of::<goodix_ic_info_misc>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ic_info_misc>()];
const _: [(); 34] = [(); core::mem::offset_of!(goodix_ic_info_misc, pack_max_num)];
const _: [(); 35] = [(); core::mem::offset_of!(goodix_ic_info_misc, pack_compress_version)];

// module-local | clang sizeof=89 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_info_param {
    pub drv_num: u8, // offset=0
    pub sen_num: u8, // offset=1
    pub button_num: u8, // offset=2
    pub force_num: u8, // offset=3
    pub active_scan_rate_num: u8, // offset=4
    _pad_0: [u8; 16],
    pub mutual_freq_num: u8, // offset=21
    _pad_1: [u8; 16],
    pub self_tx_freq_num: u8, // offset=38
    _pad_2: [u8; 16],
    pub self_rx_freq_num: u8, // offset=55
    _pad_3: [u8; 16],
    pub stylus_freq_num: u8, // offset=72
    _pad_4: [u8; 16],
}
unsafe impl Sync for goodix_ic_info_param {}
impl goodix_ic_info_param {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_active_scan_rate(this: *mut Self) -> *mut [u16; 8] {
        (this as *mut u8).add(5) as *mut [u16; 8]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_active_scan_rate(this: *const Self) -> [u16; 8] {
        core::ptr::read_unaligned((this as *const u8).add(5) as *const [u16; 8])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_active_scan_rate(this: *mut Self, __val: [u16; 8]) {
        core::ptr::write_unaligned((this as *mut u8).add(5) as *mut [u16; 8], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_mutual_freq(this: *mut Self) -> *mut [u16; 8] {
        (this as *mut u8).add(22) as *mut [u16; 8]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_mutual_freq(this: *const Self) -> [u16; 8] {
        core::ptr::read_unaligned((this as *const u8).add(22) as *const [u16; 8])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_mutual_freq(this: *mut Self, __val: [u16; 8]) {
        core::ptr::write_unaligned((this as *mut u8).add(22) as *mut [u16; 8], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_rx_freq(this: *mut Self) -> *mut [u16; 8] {
        (this as *mut u8).add(56) as *mut [u16; 8]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_rx_freq(this: *const Self) -> [u16; 8] {
        core::ptr::read_unaligned((this as *const u8).add(56) as *const [u16; 8])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_rx_freq(this: *mut Self, __val: [u16; 8]) {
        core::ptr::write_unaligned((this as *mut u8).add(56) as *mut [u16; 8], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_self_tx_freq(this: *mut Self) -> *mut [u16; 8] {
        (this as *mut u8).add(39) as *mut [u16; 8]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_self_tx_freq(this: *const Self) -> [u16; 8] {
        core::ptr::read_unaligned((this as *const u8).add(39) as *const [u16; 8])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_self_tx_freq(this: *mut Self, __val: [u16; 8]) {
        core::ptr::write_unaligned((this as *mut u8).add(39) as *mut [u16; 8], __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_stylus_freq(this: *mut Self) -> *mut [u16; 8] {
        (this as *mut u8).add(73) as *mut [u16; 8]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_stylus_freq(this: *const Self) -> [u16; 8] {
        core::ptr::read_unaligned((this as *const u8).add(73) as *const [u16; 8])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_stylus_freq(this: *mut Self, __val: [u16; 8]) {
        core::ptr::write_unaligned((this as *mut u8).add(73) as *mut [u16; 8], __val);
    }
}
const _: [(); 89] = [(); core::mem::size_of::<goodix_ic_info_param>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ic_info_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ic_info_param, drv_num)];
const _: [(); 1] = [(); core::mem::offset_of!(goodix_ic_info_param, sen_num)];
const _: [(); 2] = [(); core::mem::offset_of!(goodix_ic_info_param, button_num)];
const _: [(); 3] = [(); core::mem::offset_of!(goodix_ic_info_param, force_num)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ic_info_param, active_scan_rate_num)];
const _: [(); 21] = [(); core::mem::offset_of!(goodix_ic_info_param, mutual_freq_num)];
const _: [(); 38] = [(); core::mem::offset_of!(goodix_ic_info_param, self_tx_freq_num)];
const _: [(); 55] = [(); core::mem::offset_of!(goodix_ic_info_param, self_rx_freq_num)];
const _: [(); 72] = [(); core::mem::offset_of!(goodix_ic_info_param, stylus_freq_num)];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ic_info_version {
    pub info_customer_id: u8, // offset=0
    pub info_version_id: u8, // offset=1
    pub ic_die_id: u8, // offset=2
    pub ic_version_id: u8, // offset=3
    _pad_0: [u8; 4],
    pub config_version: u8, // offset=8
    pub frame_data_customer_id: u8, // offset=9
    pub frame_data_version_id: u8, // offset=10
    pub touch_data_customer_id: u8, // offset=11
    pub touch_data_version_id: u8, // offset=12
    pub reserved: [u8; 3], // offset=13
}
unsafe impl Sync for goodix_ic_info_version {}
impl goodix_ic_info_version {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_config_id(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(4) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_config_id(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_config_id(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u32, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<goodix_ic_info_version>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ic_info_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ic_info_version, info_customer_id)];
const _: [(); 1] = [(); core::mem::offset_of!(goodix_ic_info_version, info_version_id)];
const _: [(); 2] = [(); core::mem::offset_of!(goodix_ic_info_version, ic_die_id)];
const _: [(); 3] = [(); core::mem::offset_of!(goodix_ic_info_version, ic_version_id)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ic_info_version, config_version)];
const _: [(); 9] = [(); core::mem::offset_of!(goodix_ic_info_version, frame_data_customer_id)];
const _: [(); 10] = [(); core::mem::offset_of!(goodix_ic_info_version, frame_data_version_id)];
const _: [(); 11] = [(); core::mem::offset_of!(goodix_ic_info_version, touch_data_customer_id)];
const _: [(); 12] = [(); core::mem::offset_of!(goodix_ic_info_version, touch_data_version_id)];
const _: [(); 13] = [(); core::mem::offset_of!(goodix_ic_info_version, reserved)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_module {
    pub head: list_head, // offset=0
    pub initilized: bool, // offset=16
    _pad_0: [u8; 7],
    pub mutex: mutex, // offset=24
    pub wq: *mut workqueue_struct, // offset=48
    pub core_data: *mut goodix_ts_core, // offset=56
}
unsafe impl Sync for goodix_module {}
const _: [(); 64] = [(); core::mem::size_of::<goodix_module>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_module>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_module, head)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_module, initilized)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_module, mutex)];
const _: [(); 48] = [(); core::mem::offset_of!(goodix_module, wq)];
const _: [(); 56] = [(); core::mem::offset_of!(goodix_module, core_data)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_pen_coords {
    pub status: i32, // offset=0
    pub tool_type: i32, // offset=4
    pub x: u32, // offset=8
    pub y: u32, // offset=12
    pub p: u32, // offset=16
    pub tilt_x: i8, // offset=20
    pub tilt_y: i8, // offset=21
    _pad_0: [u8; 2],
}
unsafe impl Sync for goodix_pen_coords {}
const _: [(); 24] = [(); core::mem::size_of::<goodix_pen_coords>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_pen_coords>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_pen_coords, status)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_pen_coords, tool_type)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_pen_coords, x)];
const _: [(); 12] = [(); core::mem::offset_of!(goodix_pen_coords, y)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_pen_coords, p)];
const _: [(); 20] = [(); core::mem::offset_of!(goodix_pen_coords, tilt_x)];
const _: [(); 21] = [(); core::mem::offset_of!(goodix_pen_coords, tilt_y)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_pen_data {
    pub coords: goodix_pen_coords, // offset=0
    pub keys: [goodix_ts_key; 2], // offset=24
}
unsafe impl Sync for goodix_pen_data {}
const _: [(); 40] = [(); core::mem::size_of::<goodix_pen_data>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_pen_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_pen_data, coords)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_pen_data, keys)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_tools_dev {
    pub ts_core: *mut goodix_ts_core, // offset=0
    pub head: list_head, // offset=8
    pub ops_mode: u32, // offset=24
    pub rawdiffcmd: goodix_ts_cmd, // offset=28
    pub normalcmd: goodix_ts_cmd, // offset=44
    _pad_0: [u8; 4],
    pub wq: wait_queue_head, // offset=64
    pub mutex: mutex, // offset=88
    pub in_use: atomic_t, // offset=112
    _pad_1: [u8; 4],
    pub module: goodix_ext_module, // offset=120
}
unsafe impl Sync for goodix_tools_dev {}
const _: [(); 264] = [(); core::mem::size_of::<goodix_tools_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_tools_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_tools_dev, ts_core)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_tools_dev, head)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_tools_dev, ops_mode)];
const _: [(); 28] = [(); core::mem::offset_of!(goodix_tools_dev, rawdiffcmd)];
const _: [(); 44] = [(); core::mem::offset_of!(goodix_tools_dev, normalcmd)];
const _: [(); 64] = [(); core::mem::offset_of!(goodix_tools_dev, wq)];
const _: [(); 88] = [(); core::mem::offset_of!(goodix_tools_dev, mutex)];
const _: [(); 112] = [(); core::mem::offset_of!(goodix_tools_dev, in_use)];
const _: [(); 120] = [(); core::mem::offset_of!(goodix_tools_dev, module)];

// module-local | clang sizeof=204 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_touch_data {
    pub touch_num: i32, // offset=0
    pub coords: [goodix_ts_coords; 10], // offset=4
}
unsafe impl Sync for goodix_touch_data {}
const _: [(); 204] = [(); core::mem::size_of::<goodix_touch_data>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_touch_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_touch_data, touch_num)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_touch_data, coords)];

// module-local | clang sizeof=172 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_board_data {
    pub avdd_name: [u8; 32], // offset=0
    pub iovdd_name: [u8; 32], // offset=32
    pub reset_gpio: i32, // offset=64
    pub irq_gpio: i32, // offset=68
    pub avdd_gpio: i32, // offset=72
    pub iovdd_gpio: i32, // offset=76
    pub irq_flags: u32, // offset=80
    pub swap_axis: u32, // offset=84
    pub panel_max_x: u32, // offset=88
    pub panel_max_y: u32, // offset=92
    pub panel_max_w: u32, // offset=96
    pub panel_max_p: u32, // offset=100
    pub invert_xy: bool, // offset=104
    pub pen_enable: bool, // offset=105
    pub fw_name: [u8; 32], // offset=106
    pub cfg_bin_name: [u8; 32], // offset=138
    _pad_0: [u8; 2],
}
unsafe impl Sync for goodix_ts_board_data {}
const _: [(); 172] = [(); core::mem::size_of::<goodix_ts_board_data>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_ts_board_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_board_data, avdd_name)];
const _: [(); 32] = [(); core::mem::offset_of!(goodix_ts_board_data, iovdd_name)];
const _: [(); 64] = [(); core::mem::offset_of!(goodix_ts_board_data, reset_gpio)];
const _: [(); 68] = [(); core::mem::offset_of!(goodix_ts_board_data, irq_gpio)];
const _: [(); 72] = [(); core::mem::offset_of!(goodix_ts_board_data, avdd_gpio)];
const _: [(); 76] = [(); core::mem::offset_of!(goodix_ts_board_data, iovdd_gpio)];
const _: [(); 80] = [(); core::mem::offset_of!(goodix_ts_board_data, irq_flags)];
const _: [(); 84] = [(); core::mem::offset_of!(goodix_ts_board_data, swap_axis)];
const _: [(); 88] = [(); core::mem::offset_of!(goodix_ts_board_data, panel_max_x)];
const _: [(); 92] = [(); core::mem::offset_of!(goodix_ts_board_data, panel_max_y)];
const _: [(); 96] = [(); core::mem::offset_of!(goodix_ts_board_data, panel_max_w)];
const _: [(); 100] = [(); core::mem::offset_of!(goodix_ts_board_data, panel_max_p)];
const _: [(); 104] = [(); core::mem::offset_of!(goodix_ts_board_data, invert_xy)];
const _: [(); 105] = [(); core::mem::offset_of!(goodix_ts_board_data, pen_enable)];
const _: [(); 106] = [(); core::mem::offset_of!(goodix_ts_board_data, fw_name)];
const _: [(); 138] = [(); core::mem::offset_of!(goodix_ts_board_data, cfg_bin_name)];

// module-local | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_cmd {
    pub state: u8, // offset=0
    pub ack: u8, // offset=1
    pub len: u8, // offset=2
    pub cmd: u8, // offset=3
    pub data: [u8; 10], // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for goodix_ts_cmd {}
impl goodix_ts_cmd {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_buf(this: *mut Self) -> *mut [u8; 16] {
        (this as *mut u8).add(0) as *mut [u8; 16]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_buf(this: *const Self) -> [u8; 16] {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const [u8; 16])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_buf(this: *mut Self, __val: [u8; 16]) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut [u8; 16], __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<goodix_ts_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<goodix_ts_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_cmd, state)];
const _: [(); 1] = [(); core::mem::offset_of!(goodix_ts_cmd, ack)];
const _: [(); 2] = [(); core::mem::offset_of!(goodix_ts_cmd, len)];
const _: [(); 3] = [(); core::mem::offset_of!(goodix_ts_cmd, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ts_cmd, data)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_coords {
    pub status: i32, // offset=0
    pub x: u32, // offset=4
    pub y: u32, // offset=8
    pub w: u32, // offset=12
    pub p: u32, // offset=16
}
unsafe impl Sync for goodix_ts_coords {}
const _: [(); 20] = [(); core::mem::size_of::<goodix_ts_coords>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_ts_coords>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_coords, status)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ts_coords, x)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ts_coords, y)];
const _: [(); 12] = [(); core::mem::offset_of!(goodix_ts_coords, w)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ts_coords, p)];

// module-local | clang sizeof=1112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_core {
    pub init_stage: i32, // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=8
    pub fw_version: goodix_fw_version, // offset=16
    pub ic_info: goodix_ic_info, // offset=44
    _pad_1: [u8; 5],
    pub bus: *mut goodix_bus_interface, // offset=280
    pub board_data: goodix_ts_board_data, // offset=288
    _pad_2: [u8; 4],
    pub hw_ops: *mut goodix_ts_hw_ops, // offset=464
    pub input_dev: *mut input_dev, // offset=472
    pub pen_dev: *mut input_dev, // offset=480
    pub ts_event: goodix_ts_event, // offset=488
    _pad_3: [u8; 4],
    pub ic_configs: [*mut goodix_ic_config; 8], // offset=760
    pub avdd: *mut regulator, // offset=824
    pub iovdd: *mut regulator, // offset=832
    pub gesture_type: u8, // offset=840
    _pad_4: [u8; 3],
    pub power_on: i32, // offset=844
    pub irq: i32, // offset=848
    _pad_5: [u8; 4],
    pub irq_trig_cnt: u64, // offset=856
    pub irq_enabled: atomic_t, // offset=864
    pub suspended: atomic_t, // offset=868
    pub tools_ctrl_sync: bool, // offset=872
    _pad_6: [u8; 7],
    pub ts_notifier: notifier_block, // offset=880
    pub ts_esd: goodix_ts_esd, // offset=904
    pub esd_initialized: bool, // offset=1032
    pub ready: bool, // offset=1033
    _pad_7: [u8; 6],
    pub fb_notifier: notifier_block, // offset=1040
    pub notifier_cookie: *mut core::ffi::c_void, // offset=1064
    pub touch_environment: *const u8, // offset=1072
    pub qts_en: bool, // offset=1080
    _pad_8: [u8; 7],
    pub tui_transition_lock: mutex, // offset=1088
}
unsafe impl Sync for goodix_ts_core {}
const _: [(); 1112] = [(); core::mem::size_of::<goodix_ts_core>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ts_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_core, init_stage)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ts_core, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ts_core, fw_version)];
const _: [(); 44] = [(); core::mem::offset_of!(goodix_ts_core, ic_info)];
const _: [(); 280] = [(); core::mem::offset_of!(goodix_ts_core, bus)];
const _: [(); 288] = [(); core::mem::offset_of!(goodix_ts_core, board_data)];
const _: [(); 464] = [(); core::mem::offset_of!(goodix_ts_core, hw_ops)];
const _: [(); 472] = [(); core::mem::offset_of!(goodix_ts_core, input_dev)];
const _: [(); 480] = [(); core::mem::offset_of!(goodix_ts_core, pen_dev)];
const _: [(); 488] = [(); core::mem::offset_of!(goodix_ts_core, ts_event)];
const _: [(); 760] = [(); core::mem::offset_of!(goodix_ts_core, ic_configs)];
const _: [(); 824] = [(); core::mem::offset_of!(goodix_ts_core, avdd)];
const _: [(); 832] = [(); core::mem::offset_of!(goodix_ts_core, iovdd)];
const _: [(); 840] = [(); core::mem::offset_of!(goodix_ts_core, gesture_type)];
const _: [(); 844] = [(); core::mem::offset_of!(goodix_ts_core, power_on)];
const _: [(); 848] = [(); core::mem::offset_of!(goodix_ts_core, irq)];
const _: [(); 856] = [(); core::mem::offset_of!(goodix_ts_core, irq_trig_cnt)];
const _: [(); 864] = [(); core::mem::offset_of!(goodix_ts_core, irq_enabled)];
const _: [(); 868] = [(); core::mem::offset_of!(goodix_ts_core, suspended)];
const _: [(); 872] = [(); core::mem::offset_of!(goodix_ts_core, tools_ctrl_sync)];
const _: [(); 880] = [(); core::mem::offset_of!(goodix_ts_core, ts_notifier)];
const _: [(); 904] = [(); core::mem::offset_of!(goodix_ts_core, ts_esd)];
const _: [(); 1032] = [(); core::mem::offset_of!(goodix_ts_core, esd_initialized)];
const _: [(); 1033] = [(); core::mem::offset_of!(goodix_ts_core, ready)];
const _: [(); 1040] = [(); core::mem::offset_of!(goodix_ts_core, fb_notifier)];
const _: [(); 1064] = [(); core::mem::offset_of!(goodix_ts_core, notifier_cookie)];
const _: [(); 1072] = [(); core::mem::offset_of!(goodix_ts_core, touch_environment)];
const _: [(); 1080] = [(); core::mem::offset_of!(goodix_ts_core, qts_en)];
const _: [(); 1088] = [(); core::mem::offset_of!(goodix_ts_core, tui_transition_lock)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_esd {
    pub irq_status: bool, // offset=0
    _pad_0: [u8; 3],
    pub esd_on: atomic_t, // offset=4
    pub esd_work: delayed_work, // offset=8
    pub esd_notifier: notifier_block, // offset=96
    pub ts_core: *mut goodix_ts_core, // offset=120
}
unsafe impl Sync for goodix_ts_esd {}
const _: [(); 128] = [(); core::mem::size_of::<goodix_ts_esd>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ts_esd>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_esd, irq_status)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ts_esd, esd_on)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ts_esd, esd_work)];
const _: [(); 96] = [(); core::mem::offset_of!(goodix_ts_esd, esd_notifier)];
const _: [(); 120] = [(); core::mem::offset_of!(goodix_ts_esd, ts_core)];

// module-local | clang sizeof=268 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_event {
    pub event_type: u32, // offset=0
    pub request_code: u8, // offset=4
    pub gesture_type: u8, // offset=5
    pub gesture_data: [u8; 16], // offset=6
    _pad_0: [u8; 2],
    pub touch_data: goodix_touch_data, // offset=24
    pub pen_data: goodix_pen_data, // offset=228
}
unsafe impl Sync for goodix_ts_event {}
const _: [(); 268] = [(); core::mem::size_of::<goodix_ts_event>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_ts_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_event, event_type)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ts_event, request_code)];
const _: [(); 5] = [(); core::mem::offset_of!(goodix_ts_event, gesture_type)];
const _: [(); 6] = [(); core::mem::offset_of!(goodix_ts_event, gesture_data)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_ts_event, touch_data)];
const _: [(); 228] = [(); core::mem::offset_of!(goodix_ts_event, pen_data)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_hw_ops {
    pub power_on: Option<unsafe extern "C" fn(*mut goodix_ts_core, bool) -> i32>, // offset=0
    pub resume: Option<unsafe extern "C" fn(*mut goodix_ts_core) -> i32>, // offset=8
    pub suspend: Option<unsafe extern "C" fn(*mut goodix_ts_core) -> i32>, // offset=16
    pub gesture: Option<unsafe extern "C" fn(*mut goodix_ts_core, i32) -> i32>, // offset=24
    pub reset: Option<unsafe extern "C" fn(*mut goodix_ts_core, i32) -> i32>, // offset=32
    pub irq_enable: Option<unsafe extern "C" fn(*mut goodix_ts_core, bool) -> i32>, // offset=40
    pub read: Option<unsafe extern "C" fn(*mut goodix_ts_core, u32, *mut u8, u32) -> i32>, // offset=48
    pub write: Option<unsafe extern "C" fn(*mut goodix_ts_core, u32, *mut u8, u32) -> i32>, // offset=56
    pub send_cmd: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ts_cmd) -> i32>, // offset=64
    pub send_config: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut u8, i32) -> i32>, // offset=72
    pub read_config: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut u8, i32) -> i32>, // offset=80
    pub read_version: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_fw_version) -> i32>, // offset=88
    pub get_ic_info: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ic_info) -> i32>, // offset=96
    pub esd_check: Option<unsafe extern "C" fn(*mut goodix_ts_core) -> i32>, // offset=104
    pub event_handler: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut goodix_ts_event) -> i32>, // offset=112
    pub after_event_handler: Option<unsafe extern "C" fn(*mut goodix_ts_core) -> i32>, // offset=120
    pub get_capacitance_data: Option<unsafe extern "C" fn(*mut goodix_ts_core, *mut ts_rawdata_info) -> i32>, // offset=128
}
unsafe impl Sync for goodix_ts_hw_ops {}
const _: [(); 136] = [(); core::mem::size_of::<goodix_ts_hw_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ts_hw_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_hw_ops, power_on)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ts_hw_ops, resume)];
const _: [(); 16] = [(); core::mem::offset_of!(goodix_ts_hw_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(goodix_ts_hw_ops, gesture)];
const _: [(); 32] = [(); core::mem::offset_of!(goodix_ts_hw_ops, reset)];
const _: [(); 40] = [(); core::mem::offset_of!(goodix_ts_hw_ops, irq_enable)];
const _: [(); 48] = [(); core::mem::offset_of!(goodix_ts_hw_ops, read)];
const _: [(); 56] = [(); core::mem::offset_of!(goodix_ts_hw_ops, write)];
const _: [(); 64] = [(); core::mem::offset_of!(goodix_ts_hw_ops, send_cmd)];
const _: [(); 72] = [(); core::mem::offset_of!(goodix_ts_hw_ops, send_config)];
const _: [(); 80] = [(); core::mem::offset_of!(goodix_ts_hw_ops, read_config)];
const _: [(); 88] = [(); core::mem::offset_of!(goodix_ts_hw_ops, read_version)];
const _: [(); 96] = [(); core::mem::offset_of!(goodix_ts_hw_ops, get_ic_info)];
const _: [(); 104] = [(); core::mem::offset_of!(goodix_ts_hw_ops, esd_check)];
const _: [(); 112] = [(); core::mem::offset_of!(goodix_ts_hw_ops, event_handler)];
const _: [(); 120] = [(); core::mem::offset_of!(goodix_ts_hw_ops, after_event_handler)];
const _: [(); 128] = [(); core::mem::offset_of!(goodix_ts_hw_ops, get_capacitance_data)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_key {
    pub status: i32, // offset=0
    pub code: i32, // offset=4
}
unsafe impl Sync for goodix_ts_key {}
const _: [(); 8] = [(); core::mem::size_of::<goodix_ts_key>()];
const _: [(); 4] = [(); core::mem::align_of::<goodix_ts_key>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_key, status)];
const _: [(); 4] = [(); core::mem::offset_of!(goodix_ts_key, code)];

// module-local | clang sizeof=104264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct goodix_ts_test {
    pub ts: *mut goodix_ts_core, // offset=0
    pub test_params: ts_test_params, // offset=8
    pub rawdata: [ts_test_rawdata; 1], // offset=64296
    pub accord_arr: [ts_test_rawdata; 1], // offset=72100
    pub noisedata: [ts_test_rawdata; 1], // offset=79904
    pub test_config: goodix_ic_config, // offset=87708
    pub self_rawdata: ts_test_self_rawdata, // offset=91808
    pub self_noisedata: ts_test_self_rawdata, // offset=92068
    pub short_res: ts_short_res, // offset=92328
    pub open_res: ts_open_res, // offset=92450
    pub test_result: [u8; 10], // offset=104150
    pub test_info: [u8; 100], // offset=104160
    _pad_0: [u8; 4],
}
unsafe impl Sync for goodix_ts_test {}
const _: [(); 104264] = [(); core::mem::size_of::<goodix_ts_test>()];
const _: [(); 8] = [(); core::mem::align_of::<goodix_ts_test>()];
const _: [(); 0] = [(); core::mem::offset_of!(goodix_ts_test, ts)];
const _: [(); 8] = [(); core::mem::offset_of!(goodix_ts_test, test_params)];
const _: [(); 64296] = [(); core::mem::offset_of!(goodix_ts_test, rawdata)];
const _: [(); 72100] = [(); core::mem::offset_of!(goodix_ts_test, accord_arr)];
const _: [(); 79904] = [(); core::mem::offset_of!(goodix_ts_test, noisedata)];
const _: [(); 87708] = [(); core::mem::offset_of!(goodix_ts_test, test_config)];
const _: [(); 91808] = [(); core::mem::offset_of!(goodix_ts_test, self_rawdata)];
const _: [(); 92068] = [(); core::mem::offset_of!(goodix_ts_test, self_noisedata)];
const _: [(); 92328] = [(); core::mem::offset_of!(goodix_ts_test, short_res)];
const _: [(); 92450] = [(); core::mem::offset_of!(goodix_ts_test, open_res)];
const _: [(); 104150] = [(); core::mem::offset_of!(goodix_ts_test, test_result)];
const _: [(); 104160] = [(); core::mem::offset_of!(goodix_ts_test, test_info)];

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
    _pad_1: [u8; 8],
    pub absbit: [u64; 1], // offset=152
    _pad_2: [u8; 344],
    pub mutex: mutex, // offset=504
    _pad_3: [u8; 8],
    pub dev: device, // offset=536
    _pad_4: [u8; 88],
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
const _: [(); 152] = [(); core::mem::offset_of!(input_dev, absbit)];
const _: [(); 504] = [(); core::mem::offset_of!(input_dev, mutex)];
const _: [(); 536] = [(); core::mem::offset_of!(input_dev, dev)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_id {
    _pad_0: [u8; 2],
    pub vendor: u16, // offset=2
    pub product: u16, // offset=4
    pub version: u16, // offset=6
}
unsafe impl Sync for input_id {}
const _: [(); 8] = [(); core::mem::size_of::<input_id>()];
const _: [(); 2] = [(); core::mem::align_of::<input_id>()];
const _: [(); 2] = [(); core::mem::offset_of!(input_id, vendor)];
const _: [(); 4] = [(); core::mem::offset_of!(input_id, product)];
const _: [(); 6] = [(); core::mem::offset_of!(input_id, version)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_type {
    pub release: Option<unsafe extern "C" fn(*mut kobject)>, // offset=0
    pub sysfs_ops: *const sysfs_ops, // offset=8
    _pad_0: [u8; 32],
}
unsafe impl Sync for kobj_type {}
const _: [(); 48] = [(); core::mem::size_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_type, release)];
const _: [(); 8] = [(); core::mem::offset_of!(kobj_type, sysfs_ops)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct optimistic_spin_queue {
    pub tail: atomic_t, // offset=0
}
unsafe impl Sync for optimistic_spin_queue {}
const _: [(); 4] = [(); core::mem::size_of::<optimistic_spin_queue>()];
const _: [(); 4] = [(); core::mem::align_of::<optimistic_spin_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(optimistic_spin_queue, tail)];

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

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct params_info_t {
    pub max_drv_num: u32, // offset=0
    pub max_sen_num: u32, // offset=4
    pub drv_map: *mut u8, // offset=8
    pub sen_map: *mut u8, // offset=16
    pub short_test_time_reg: u32, // offset=24
    pub short_test_status_reg: u32, // offset=28
    pub short_test_result_reg: u32, // offset=32
    pub drv_drv_selfcode_reg: u32, // offset=36
    pub sen_sen_selfcode_reg: u32, // offset=40
    pub drv_sen_selfcode_reg: u32, // offset=44
    pub diffcode_data_reg: u32, // offset=48
    pub short_test_dump_num: u16, // offset=52
    pub dft_short_threshold: u16, // offset=54
    pub short_diffcode_threshold: u16, // offset=56
    _pad_0: [u8; 6],
}
unsafe impl Sync for params_info_t {}
const _: [(); 64] = [(); core::mem::size_of::<params_info_t>()];
const _: [(); 8] = [(); core::mem::align_of::<params_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(params_info_t, max_drv_num)];
const _: [(); 4] = [(); core::mem::offset_of!(params_info_t, max_sen_num)];
const _: [(); 8] = [(); core::mem::offset_of!(params_info_t, drv_map)];
const _: [(); 16] = [(); core::mem::offset_of!(params_info_t, sen_map)];
const _: [(); 24] = [(); core::mem::offset_of!(params_info_t, short_test_time_reg)];
const _: [(); 28] = [(); core::mem::offset_of!(params_info_t, short_test_status_reg)];
const _: [(); 32] = [(); core::mem::offset_of!(params_info_t, short_test_result_reg)];
const _: [(); 36] = [(); core::mem::offset_of!(params_info_t, drv_drv_selfcode_reg)];
const _: [(); 40] = [(); core::mem::offset_of!(params_info_t, sen_sen_selfcode_reg)];
const _: [(); 44] = [(); core::mem::offset_of!(params_info_t, drv_sen_selfcode_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(params_info_t, diffcode_data_reg)];
const _: [(); 52] = [(); core::mem::offset_of!(params_info_t, short_test_dump_num)];
const _: [(); 54] = [(); core::mem::offset_of!(params_info_t, dft_short_threshold)];
const _: [(); 56] = [(); core::mem::offset_of!(params_info_t, short_diffcode_threshold)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    pub name: *const u8, // offset=0
    pub id: i32, // offset=8
    _pad_0: [u8; 4],
    pub dev: device, // offset=16
    _pad_1: [u8; 24],
    pub num_resources: u32, // offset=864
    _pad_2: [u8; 28],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_device, name)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_device, id)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];
const _: [(); 864] = [(); core::mem::offset_of!(platform_device, num_resources)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct platform_device_id {
    pub name: [u8; 24], // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for platform_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<platform_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_device_id, name)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    pub id_table: *const platform_device_id, // offset=192
    _pad_1: [u8; 8],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];
const _: [(); 192] = [(); core::mem::offset_of!(platform_driver, id_table)];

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
    _pad_0: [u8; 8],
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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rw_semaphore {
    pub count: atomic64_t, // offset=0
    pub owner: atomic64_t, // offset=8
    pub osq: optimistic_spin_queue, // offset=16
    pub wait_lock: raw_spinlock, // offset=20
    pub first_waiter: *mut rwsem_waiter, // offset=24
}
unsafe impl Sync for rw_semaphore {}
const _: [(); 32] = [(); core::mem::size_of::<rw_semaphore>()];
const _: [(); 8] = [(); core::mem::align_of::<rw_semaphore>()];
const _: [(); 0] = [(); core::mem::offset_of!(rw_semaphore, count)];
const _: [(); 8] = [(); core::mem::offset_of!(rw_semaphore, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(rw_semaphore, osq)];
const _: [(); 20] = [(); core::mem::offset_of!(rw_semaphore, wait_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(rw_semaphore, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rwsem_waiter { _opaque: [u8; 0] }
unsafe impl Sync for rwsem_waiter {}

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 104],
    pub private: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];
const _: [(); 104] = [(); core::mem::offset_of!(seq_file, private)];

// kernel-abi | clang sizeof=1008 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 12],
    pub bits_per_word: u8, // offset=836
    _pad_1: [u8; 3],
    pub mode: u32, // offset=840
    _pad_2: [u8; 164],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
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
impl spi_transfer {
    #[inline(always)]
    pub const unsafe fn __bf_get_cs_change(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(72);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cs_change(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(72);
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
const _: [(); 136] = [(); core::mem::size_of::<spi_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_transfer, tx_buf)];
const _: [(); 8] = [(); core::mem::offset_of!(spi_transfer, rx_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(spi_transfer, len)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sysfs_ops {
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *mut u8) -> i64>, // offset=0
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *const u8, u64) -> i64>, // offset=8
}
unsafe impl Sync for sysfs_ops {}
const _: [(); 16] = [(); core::mem::size_of::<sysfs_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sysfs_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(sysfs_ops, show)];
const _: [(); 8] = [(); core::mem::offset_of!(sysfs_ops, store)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct test_result_t {
    pub result: u8, // offset=0
    pub drv_drv_num: u8, // offset=1
    pub sen_sen_num: u8, // offset=2
    pub drv_sen_num: u8, // offset=3
    pub drv_gnd_avdd_num: u8, // offset=4
    pub sen_gnd_avdd_num: u8, // offset=5
    pub checksum: u16, // offset=6
}
unsafe impl Sync for test_result_t {}
const _: [(); 8] = [(); core::mem::size_of::<test_result_t>()];
const _: [(); 1] = [(); core::mem::align_of::<test_result_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(test_result_t, result)];
const _: [(); 1] = [(); core::mem::offset_of!(test_result_t, drv_drv_num)];
const _: [(); 2] = [(); core::mem::offset_of!(test_result_t, sen_sen_num)];
const _: [(); 3] = [(); core::mem::offset_of!(test_result_t, drv_sen_num)];
const _: [(); 4] = [(); core::mem::offset_of!(test_result_t, drv_gnd_avdd_num)];
const _: [(); 5] = [(); core::mem::offset_of!(test_result_t, sen_gnd_avdd_num)];
const _: [(); 6] = [(); core::mem::offset_of!(test_result_t, checksum)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// module-local | clang sizeof=11700 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_open_res {
    pub beyond_max_limit_cnt: [u8; 3900], // offset=0
    pub beyond_min_limit_cnt: [u8; 3900], // offset=3900
    pub beyond_accord_limit_cnt: [u8; 3900], // offset=7800
}
unsafe impl Sync for ts_open_res {}
const _: [(); 11700] = [(); core::mem::size_of::<ts_open_res>()];
const _: [(); 1] = [(); core::mem::align_of::<ts_open_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_open_res, beyond_max_limit_cnt)];
const _: [(); 3900] = [(); core::mem::offset_of!(ts_open_res, beyond_min_limit_cnt)];
const _: [(); 7800] = [(); core::mem::offset_of!(ts_open_res, beyond_accord_limit_cnt)];

// module-local | clang sizeof=14104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_rawdata_info {
    pub used_size: i32, // offset=0
    pub buff: [i16; 7000], // offset=4
    pub result: [u8; 100], // offset=14004
}
unsafe impl Sync for ts_rawdata_info {}
const _: [(); 14104] = [(); core::mem::size_of::<ts_rawdata_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ts_rawdata_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_rawdata_info, used_size)];
const _: [(); 4] = [(); core::mem::offset_of!(ts_rawdata_info, buff)];
const _: [(); 14004] = [(); core::mem::offset_of!(ts_rawdata_info, result)];

// module-local | clang sizeof=122 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_short_res {
    pub short_num: u8, // offset=0
    _pad_0: [u8; 1],
    pub short_msg: [i16; 60], // offset=2
}
unsafe impl Sync for ts_short_res {}
const _: [(); 122] = [(); core::mem::size_of::<ts_short_res>()];
const _: [(); 2] = [(); core::mem::align_of::<ts_short_res>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_short_res, short_num)];
const _: [(); 2] = [(); core::mem::offset_of!(ts_short_res, short_msg)];

// module-local | clang sizeof=64288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_test_params {
    pub test_items: [bool; 10], // offset=0
    _pad_0: [u8; 2],
    pub rawdata_addr: u32, // offset=12
    pub noisedata_addr: u32, // offset=16
    pub self_rawdata_addr: u32, // offset=20
    pub self_noisedata_addr: u32, // offset=24
    pub drv_num: u32, // offset=28
    pub sen_num: u32, // offset=32
    _pad_1: [u8; 4],
    pub params_info: *mut params_info_t, // offset=40
    pub cfg_buf: [i32; 4096], // offset=48
    pub max_limits: [i32; 3900], // offset=16432
    pub min_limits: [i32; 3900], // offset=32032
    pub deviation_limits: [i32; 3900], // offset=47632
    pub self_max_limits: [i32; 127], // offset=63232
    pub self_min_limits: [i32; 127], // offset=63740
    pub noise_threshold: i32, // offset=64248
    pub self_noise_threshold: i32, // offset=64252
    pub short_threshold: u32, // offset=64256
    pub r_drv_drv_threshold: u32, // offset=64260
    pub r_drv_sen_threshold: u32, // offset=64264
    pub r_sen_sen_threshold: u32, // offset=64268
    pub r_drv_gnd_threshold: u32, // offset=64272
    pub r_sen_gnd_threshold: u32, // offset=64276
    pub avdd_value: u32, // offset=64280
    _pad_2: [u8; 4],
}
unsafe impl Sync for ts_test_params {}
const _: [(); 64288] = [(); core::mem::size_of::<ts_test_params>()];
const _: [(); 8] = [(); core::mem::align_of::<ts_test_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_test_params, test_items)];
const _: [(); 12] = [(); core::mem::offset_of!(ts_test_params, rawdata_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(ts_test_params, noisedata_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(ts_test_params, self_rawdata_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(ts_test_params, self_noisedata_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(ts_test_params, drv_num)];
const _: [(); 32] = [(); core::mem::offset_of!(ts_test_params, sen_num)];
const _: [(); 40] = [(); core::mem::offset_of!(ts_test_params, params_info)];
const _: [(); 48] = [(); core::mem::offset_of!(ts_test_params, cfg_buf)];
const _: [(); 16432] = [(); core::mem::offset_of!(ts_test_params, max_limits)];
const _: [(); 32032] = [(); core::mem::offset_of!(ts_test_params, min_limits)];
const _: [(); 47632] = [(); core::mem::offset_of!(ts_test_params, deviation_limits)];
const _: [(); 63232] = [(); core::mem::offset_of!(ts_test_params, self_max_limits)];
const _: [(); 63740] = [(); core::mem::offset_of!(ts_test_params, self_min_limits)];
const _: [(); 64248] = [(); core::mem::offset_of!(ts_test_params, noise_threshold)];
const _: [(); 64252] = [(); core::mem::offset_of!(ts_test_params, self_noise_threshold)];
const _: [(); 64256] = [(); core::mem::offset_of!(ts_test_params, short_threshold)];
const _: [(); 64260] = [(); core::mem::offset_of!(ts_test_params, r_drv_drv_threshold)];
const _: [(); 64264] = [(); core::mem::offset_of!(ts_test_params, r_drv_sen_threshold)];
const _: [(); 64268] = [(); core::mem::offset_of!(ts_test_params, r_sen_sen_threshold)];
const _: [(); 64272] = [(); core::mem::offset_of!(ts_test_params, r_drv_gnd_threshold)];
const _: [(); 64276] = [(); core::mem::offset_of!(ts_test_params, r_sen_gnd_threshold)];
const _: [(); 64280] = [(); core::mem::offset_of!(ts_test_params, avdd_value)];

// module-local | clang sizeof=7804 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_test_rawdata {
    pub data: [i16; 3900], // offset=0
    pub size: u32, // offset=7800
}
unsafe impl Sync for ts_test_rawdata {}
const _: [(); 7804] = [(); core::mem::size_of::<ts_test_rawdata>()];
const _: [(); 4] = [(); core::mem::align_of::<ts_test_rawdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_test_rawdata, data)];
const _: [(); 7800] = [(); core::mem::offset_of!(ts_test_rawdata, size)];

// module-local | clang sizeof=260 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ts_test_self_rawdata {
    pub data: [i16; 127], // offset=0
    _pad_0: [u8; 2],
    pub size: u32, // offset=256
}
unsafe impl Sync for ts_test_self_rawdata {}
const _: [(); 260] = [(); core::mem::size_of::<ts_test_self_rawdata>()];
const _: [(); 4] = [(); core::mem::align_of::<ts_test_self_rawdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(ts_test_self_rawdata, data)];
const _: [(); 256] = [(); core::mem::offset_of!(ts_test_self_rawdata, size)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct update_info_t {
    pub header_size: i32, // offset=0
    pub subsys_info_offset: i32, // offset=4
    pub isp_ram_reg: u32, // offset=8
    pub flash_cmd_reg: u32, // offset=12
    pub isp_buffer_reg: u32, // offset=16
    pub config_data_reg: u32, // offset=20
    pub misctl_reg: u32, // offset=24
    pub watch_dog_reg: u32, // offset=28
    pub config_id_reg: u32, // offset=32
    pub enable_misctl_val: u32, // offset=36
}
unsafe impl Sync for update_info_t {}
const _: [(); 40] = [(); core::mem::size_of::<update_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<update_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(update_info_t, header_size)];
const _: [(); 4] = [(); core::mem::offset_of!(update_info_t, subsys_info_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(update_info_t, isp_ram_reg)];
const _: [(); 12] = [(); core::mem::offset_of!(update_info_t, flash_cmd_reg)];
const _: [(); 16] = [(); core::mem::offset_of!(update_info_t, isp_buffer_reg)];
const _: [(); 20] = [(); core::mem::offset_of!(update_info_t, config_data_reg)];
const _: [(); 24] = [(); core::mem::offset_of!(update_info_t, misctl_reg)];
const _: [(); 28] = [(); core::mem::offset_of!(update_info_t, watch_dog_reg)];
const _: [(); 32] = [(); core::mem::offset_of!(update_info_t, config_id_reg)];
const _: [(); 36] = [(); core::mem::offset_of!(update_info_t, enable_misctl_val)];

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

