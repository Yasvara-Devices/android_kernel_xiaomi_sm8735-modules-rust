// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gpiod_flags
pub const GPIOD_ASIS: u32 = 0 as u32;
pub const GPIOD_IN: u32 = 1 as u32;
pub const GPIOD_OUT_LOW: u32 = 3 as u32;
pub const GPIOD_OUT_HIGH: u32 = 7 as u32;
pub const GPIOD_OUT_LOW_OPEN_DRAIN: u32 = 11 as u32;
pub const GPIOD_OUT_HIGH_OPEN_DRAIN: u32 = 15 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum mxt_suspend_mode
pub const MXT_SUSPEND_DEEP_SLEEP: u32 = 0 as u32;
pub const MXT_SUSPEND_T9_CTRL: u32 = 1 as u32;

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

// enum t100_type
pub const MXT_T100_TYPE_FINGER: u32 = 1 as u32;
pub const MXT_T100_TYPE_PASSIVE_STYLUS: u32 = 2 as u32;
pub const MXT_T100_TYPE_HOVERING_FINGER: u32 = 4 as u32;
pub const MXT_T100_TYPE_GLOVE: u32 = 5 as u32;
pub const MXT_T100_TYPE_LARGE_TOUCH: u32 = 6 as u32;

// enum v4l_dbg_inputs
pub const MXT_V4L_INPUT_DELTAS: u32 = 0 as u32;
pub const MXT_V4L_INPUT_REFS: u32 = 1 as u32;
pub const MXT_V4L_INPUT_MAX: u32 = 2 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_986d80c7ac2c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_986d80c7ac2c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_986d80c7ac2c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_986d80c7ac2c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_986d80cb9503 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_986d80cb9503 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_986d80cb9503>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_986d80cb9503>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_986d80cf7dda {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_986d80cf7dda {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_986d80cf7dda>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_986d80cf7dda>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_986d80d000b1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_986d80d000b1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_986d80d000b1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_986d80d000b1>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct acpi_device_id {
    _pad_0: [u8; 32],
}
unsafe impl Sync for acpi_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<acpi_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<acpi_device_id>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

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
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 640],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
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
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    pub acpi_match_table: *const acpi_device_id, // offset=48
    _pad_1: [u8; 64],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 48] = [(); core::mem::offset_of!(device_driver, acpi_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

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

// kernel-abi | clang sizeof=80 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dmi_strmatch {
    _pad_0: [u8; 1],
    pub substr: [u8; 79], // offset=1
}
unsafe impl Sync for dmi_strmatch {}
impl dmi_strmatch {
    #[inline(always)]
    pub const unsafe fn __bf_get_slot(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 7) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_slot(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 80] = [(); core::mem::size_of::<dmi_strmatch>()];
const _: [(); 1] = [(); core::mem::align_of::<dmi_strmatch>()];
const _: [(); 1] = [(); core::mem::offset_of!(dmi_strmatch, substr)];

// kernel-abi | clang sizeof=344 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dmi_system_id {
    _pad_0: [u8; 16],
    pub matches: [dmi_strmatch; 4], // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for dmi_system_id {}
const _: [(); 344] = [(); core::mem::size_of::<dmi_system_id>()];
const _: [(); 8] = [(); core::mem::align_of::<dmi_system_id>()];
const _: [(); 16] = [(); core::mem::offset_of!(dmi_system_id, matches)];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_desc { _opaque: [u8; 0] }
unsafe impl Sync for gpio_desc {}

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
    pub flags: u16, // offset=0
    pub addr: u16, // offset=2
    pub name: [u8; 20], // offset=4
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_0: [u8; 4],
    pub irq: i32, // offset=860
    _pad_1: [u8; 32],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_client, flags)];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_client, name)];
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

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_dev {
    pub name: *const u8, // offset=0
    pub phys: *const u8, // offset=8
    _pad_0: [u8; 8],
    pub id: input_id, // offset=24
    pub propbit: [u64; 1], // offset=32
    _pad_1: [u8; 416],
    pub open: Option<unsafe extern "C" fn(*mut input_dev) -> i32>, // offset=456
    pub close: Option<unsafe extern "C" fn(*mut input_dev)>, // offset=464
    _pad_2: [u8; 32],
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
const _: [(); 456] = [(); core::mem::offset_of!(input_dev, open)];
const _: [(); 464] = [(); core::mem::offset_of!(input_dev, close)];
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

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_data {
    _pad_0: [u8; 56],
}
unsafe impl Sync for irq_data {}
const _: [(); 56] = [(); core::mem::size_of::<irq_data>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_data>()];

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

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mxt_cfg {
    pub raw: *mut u8, // offset=0
    pub raw_size: u64, // offset=8
    pub raw_pos: i64, // offset=16
    pub mem: *mut u8, // offset=24
    pub mem_size: u64, // offset=32
    pub start_ofs: i32, // offset=40
    pub info: mxt_info, // offset=44
    _pad_0: [u8; 5],
}
unsafe impl Sync for mxt_cfg {}
const _: [(); 56] = [(); core::mem::size_of::<mxt_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<mxt_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_cfg, raw)];
const _: [(); 8] = [(); core::mem::offset_of!(mxt_cfg, raw_size)];
const _: [(); 16] = [(); core::mem::offset_of!(mxt_cfg, raw_pos)];
const _: [(); 24] = [(); core::mem::offset_of!(mxt_cfg, mem)];
const _: [(); 32] = [(); core::mem::offset_of!(mxt_cfg, mem_size)];
const _: [(); 40] = [(); core::mem::offset_of!(mxt_cfg, start_ofs)];
const _: [(); 44] = [(); core::mem::offset_of!(mxt_cfg, info)];

// module-local | clang sizeof=2240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mxt_data {
    pub client: *mut i2c_client, // offset=0
    pub input_dev: *mut input_dev, // offset=8
    pub phys: [u8; 64], // offset=16
    pub object_table: *mut mxt_object, // offset=80
    pub info: *mut mxt_info, // offset=88
    pub raw_info_block: *mut core::ffi::c_void, // offset=96
    pub irq: u32, // offset=104
    pub max_x: u32, // offset=108
    pub max_y: u32, // offset=112
    pub invertx: bool, // offset=116
    pub inverty: bool, // offset=117
    pub xy_switch: bool, // offset=118
    pub xsize: u8, // offset=119
    pub ysize: u8, // offset=120
    pub in_bootloader: bool, // offset=121
    pub mem_size: u16, // offset=122
    pub t100_aux_ampl: u8, // offset=124
    pub t100_aux_area: u8, // offset=125
    pub t100_aux_vect: u8, // offset=126
    pub max_reportid: u8, // offset=127
    pub config_crc: u32, // offset=128
    pub info_crc: u32, // offset=132
    pub bootloader_addr: u8, // offset=136
    _pad_0: [u8; 7],
    pub msg_buf: *mut u8, // offset=144
    pub cmd_buf: *mut u8, // offset=152
    pub read_buf: *mut u8, // offset=160
    pub t6_status: u8, // offset=168
    pub update_input: bool, // offset=169
    pub last_message_count: u8, // offset=170
    pub num_touchids: u8, // offset=171
    pub multitouch: u8, // offset=172
    pub t7_cfg: t7_config, // offset=173
    _pad_1: [u8; 1],
    pub dbg: mxt_dbg, // offset=176
    pub reset_gpio: *mut gpio_desc, // offset=1984
    pub irq_gpio: *mut gpio_desc, // offset=1992
    pub use_retrigen_workaround: bool, // offset=2000
    _pad_2: [u8; 1],
    pub T5_address: u16, // offset=2002
    pub T5_msg_size: u8, // offset=2004
    pub T6_reportid: u8, // offset=2005
    pub T6_address: u16, // offset=2006
    pub T7_address: u16, // offset=2008
    pub T71_address: u16, // offset=2010
    pub T9_reportid_min: u8, // offset=2012
    pub T9_reportid_max: u8, // offset=2013
    pub T18_address: u16, // offset=2014
    pub T19_reportid: u8, // offset=2016
    _pad_3: [u8; 1],
    pub T44_address: u16, // offset=2018
    pub T100_reportid_min: u8, // offset=2020
    pub T100_reportid_max: u8, // offset=2021
    _pad_4: [u8; 2],
    pub bl_completion: completion, // offset=2024
    pub reset_completion: completion, // offset=2056
    pub crc_completion: completion, // offset=2088
    pub enable_reporting: bool, // offset=2120
    pub suspended: bool, // offset=2121
    _pad_5: [u8; 6],
    pub t19_keymap: *mut u32, // offset=2128
    pub t19_num_keys: u32, // offset=2136
    pub suspend_mode: u32, // offset=2140
    pub use_regulator: bool, // offset=2144
    _pad_6: [u8; 7],
    pub reg_vdd: *mut regulator, // offset=2152
    pub reg_avdd: *mut regulator, // offset=2160
    pub reg_xvdd: *mut regulator, // offset=2168
    pub ts_pinctrl: *mut pinctrl, // offset=2176
    pub gpio_state_active: *mut pinctrl_state, // offset=2184
    pub gpio_state_suspend: *mut pinctrl_state, // offset=2192
    pub panel_minx: u32, // offset=2200
    pub panel_miny: u32, // offset=2204
    pub panel_maxx: u32, // offset=2208
    pub panel_maxy: u32, // offset=2212
    pub disp_minx: u32, // offset=2216
    pub disp_miny: u32, // offset=2220
    pub disp_maxx: u32, // offset=2224
    pub disp_maxy: u32, // offset=2228
    pub notifier_cookie: *mut core::ffi::c_void, // offset=2232
}
unsafe impl Sync for mxt_data {}
const _: [(); 2240] = [(); core::mem::size_of::<mxt_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mxt_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(mxt_data, input_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(mxt_data, phys)];
const _: [(); 80] = [(); core::mem::offset_of!(mxt_data, object_table)];
const _: [(); 88] = [(); core::mem::offset_of!(mxt_data, info)];
const _: [(); 96] = [(); core::mem::offset_of!(mxt_data, raw_info_block)];
const _: [(); 104] = [(); core::mem::offset_of!(mxt_data, irq)];
const _: [(); 108] = [(); core::mem::offset_of!(mxt_data, max_x)];
const _: [(); 112] = [(); core::mem::offset_of!(mxt_data, max_y)];
const _: [(); 116] = [(); core::mem::offset_of!(mxt_data, invertx)];
const _: [(); 117] = [(); core::mem::offset_of!(mxt_data, inverty)];
const _: [(); 118] = [(); core::mem::offset_of!(mxt_data, xy_switch)];
const _: [(); 119] = [(); core::mem::offset_of!(mxt_data, xsize)];
const _: [(); 120] = [(); core::mem::offset_of!(mxt_data, ysize)];
const _: [(); 121] = [(); core::mem::offset_of!(mxt_data, in_bootloader)];
const _: [(); 122] = [(); core::mem::offset_of!(mxt_data, mem_size)];
const _: [(); 124] = [(); core::mem::offset_of!(mxt_data, t100_aux_ampl)];
const _: [(); 125] = [(); core::mem::offset_of!(mxt_data, t100_aux_area)];
const _: [(); 126] = [(); core::mem::offset_of!(mxt_data, t100_aux_vect)];
const _: [(); 127] = [(); core::mem::offset_of!(mxt_data, max_reportid)];
const _: [(); 128] = [(); core::mem::offset_of!(mxt_data, config_crc)];
const _: [(); 132] = [(); core::mem::offset_of!(mxt_data, info_crc)];
const _: [(); 136] = [(); core::mem::offset_of!(mxt_data, bootloader_addr)];
const _: [(); 144] = [(); core::mem::offset_of!(mxt_data, msg_buf)];
const _: [(); 152] = [(); core::mem::offset_of!(mxt_data, cmd_buf)];
const _: [(); 160] = [(); core::mem::offset_of!(mxt_data, read_buf)];
const _: [(); 168] = [(); core::mem::offset_of!(mxt_data, t6_status)];
const _: [(); 169] = [(); core::mem::offset_of!(mxt_data, update_input)];
const _: [(); 170] = [(); core::mem::offset_of!(mxt_data, last_message_count)];
const _: [(); 171] = [(); core::mem::offset_of!(mxt_data, num_touchids)];
const _: [(); 172] = [(); core::mem::offset_of!(mxt_data, multitouch)];
const _: [(); 173] = [(); core::mem::offset_of!(mxt_data, t7_cfg)];
const _: [(); 176] = [(); core::mem::offset_of!(mxt_data, dbg)];
const _: [(); 1984] = [(); core::mem::offset_of!(mxt_data, reset_gpio)];
const _: [(); 1992] = [(); core::mem::offset_of!(mxt_data, irq_gpio)];
const _: [(); 2000] = [(); core::mem::offset_of!(mxt_data, use_retrigen_workaround)];
const _: [(); 2002] = [(); core::mem::offset_of!(mxt_data, T5_address)];
const _: [(); 2004] = [(); core::mem::offset_of!(mxt_data, T5_msg_size)];
const _: [(); 2005] = [(); core::mem::offset_of!(mxt_data, T6_reportid)];
const _: [(); 2006] = [(); core::mem::offset_of!(mxt_data, T6_address)];
const _: [(); 2008] = [(); core::mem::offset_of!(mxt_data, T7_address)];
const _: [(); 2010] = [(); core::mem::offset_of!(mxt_data, T71_address)];
const _: [(); 2012] = [(); core::mem::offset_of!(mxt_data, T9_reportid_min)];
const _: [(); 2013] = [(); core::mem::offset_of!(mxt_data, T9_reportid_max)];
const _: [(); 2014] = [(); core::mem::offset_of!(mxt_data, T18_address)];
const _: [(); 2016] = [(); core::mem::offset_of!(mxt_data, T19_reportid)];
const _: [(); 2018] = [(); core::mem::offset_of!(mxt_data, T44_address)];
const _: [(); 2020] = [(); core::mem::offset_of!(mxt_data, T100_reportid_min)];
const _: [(); 2021] = [(); core::mem::offset_of!(mxt_data, T100_reportid_max)];
const _: [(); 2024] = [(); core::mem::offset_of!(mxt_data, bl_completion)];
const _: [(); 2056] = [(); core::mem::offset_of!(mxt_data, reset_completion)];
const _: [(); 2088] = [(); core::mem::offset_of!(mxt_data, crc_completion)];
const _: [(); 2120] = [(); core::mem::offset_of!(mxt_data, enable_reporting)];
const _: [(); 2121] = [(); core::mem::offset_of!(mxt_data, suspended)];
const _: [(); 2128] = [(); core::mem::offset_of!(mxt_data, t19_keymap)];
const _: [(); 2136] = [(); core::mem::offset_of!(mxt_data, t19_num_keys)];
const _: [(); 2140] = [(); core::mem::offset_of!(mxt_data, suspend_mode)];
const _: [(); 2144] = [(); core::mem::offset_of!(mxt_data, use_regulator)];
const _: [(); 2152] = [(); core::mem::offset_of!(mxt_data, reg_vdd)];
const _: [(); 2160] = [(); core::mem::offset_of!(mxt_data, reg_avdd)];
const _: [(); 2168] = [(); core::mem::offset_of!(mxt_data, reg_xvdd)];
const _: [(); 2176] = [(); core::mem::offset_of!(mxt_data, ts_pinctrl)];
const _: [(); 2184] = [(); core::mem::offset_of!(mxt_data, gpio_state_active)];
const _: [(); 2192] = [(); core::mem::offset_of!(mxt_data, gpio_state_suspend)];
const _: [(); 2200] = [(); core::mem::offset_of!(mxt_data, panel_minx)];
const _: [(); 2204] = [(); core::mem::offset_of!(mxt_data, panel_miny)];
const _: [(); 2208] = [(); core::mem::offset_of!(mxt_data, panel_maxx)];
const _: [(); 2212] = [(); core::mem::offset_of!(mxt_data, panel_maxy)];
const _: [(); 2216] = [(); core::mem::offset_of!(mxt_data, disp_minx)];
const _: [(); 2220] = [(); core::mem::offset_of!(mxt_data, disp_miny)];
const _: [(); 2224] = [(); core::mem::offset_of!(mxt_data, disp_maxx)];
const _: [(); 2228] = [(); core::mem::offset_of!(mxt_data, disp_maxy)];
const _: [(); 2232] = [(); core::mem::offset_of!(mxt_data, notifier_cookie)];

// module-local | clang sizeof=1808 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mxt_dbg {
    pub t37_address: u16, // offset=0
    pub diag_cmd_address: u16, // offset=2
    _pad_0: [u8; 4],
    pub t37_buf: *mut t37_debug, // offset=8
    pub t37_pages: u32, // offset=16
    pub t37_nodes: u32, // offset=20
    pub v4l2: v4l2_device, // offset=24
    pub format: v4l2_pix_format, // offset=144
    pub vdev: video_device, // offset=192
    pub queue: vb2_queue, // offset=1424
    pub lock: mutex, // offset=1776
    pub input: i32, // offset=1800
    _pad_1: [u8; 4],
}
unsafe impl Sync for mxt_dbg {}
const _: [(); 1808] = [(); core::mem::size_of::<mxt_dbg>()];
const _: [(); 8] = [(); core::mem::align_of::<mxt_dbg>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_dbg, t37_address)];
const _: [(); 2] = [(); core::mem::offset_of!(mxt_dbg, diag_cmd_address)];
const _: [(); 8] = [(); core::mem::offset_of!(mxt_dbg, t37_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(mxt_dbg, t37_pages)];
const _: [(); 20] = [(); core::mem::offset_of!(mxt_dbg, t37_nodes)];
const _: [(); 24] = [(); core::mem::offset_of!(mxt_dbg, v4l2)];
const _: [(); 144] = [(); core::mem::offset_of!(mxt_dbg, format)];
const _: [(); 192] = [(); core::mem::offset_of!(mxt_dbg, vdev)];
const _: [(); 1424] = [(); core::mem::offset_of!(mxt_dbg, queue)];
const _: [(); 1776] = [(); core::mem::offset_of!(mxt_dbg, lock)];
const _: [(); 1800] = [(); core::mem::offset_of!(mxt_dbg, input)];

// module-local | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mxt_info {
    pub family_id: u8, // offset=0
    pub variant_id: u8, // offset=1
    pub version: u8, // offset=2
    pub build: u8, // offset=3
    pub matrix_xsize: u8, // offset=4
    pub matrix_ysize: u8, // offset=5
    pub object_num: u8, // offset=6
}
unsafe impl Sync for mxt_info {}
const _: [(); 7] = [(); core::mem::size_of::<mxt_info>()];
const _: [(); 1] = [(); core::mem::align_of::<mxt_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_info, family_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mxt_info, variant_id)];
const _: [(); 2] = [(); core::mem::offset_of!(mxt_info, version)];
const _: [(); 3] = [(); core::mem::offset_of!(mxt_info, build)];
const _: [(); 4] = [(); core::mem::offset_of!(mxt_info, matrix_xsize)];
const _: [(); 5] = [(); core::mem::offset_of!(mxt_info, matrix_ysize)];
const _: [(); 6] = [(); core::mem::offset_of!(mxt_info, object_num)];

// module-local | clang sizeof=6 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct mxt_object {
    pub r#type: u8, // offset=0
    pub start_address: u16, // offset=1
    pub size_minus_one: u8, // offset=3
    pub instances_minus_one: u8, // offset=4
    pub num_report_ids: u8, // offset=5
}
unsafe impl Sync for mxt_object {}
const _: [(); 6] = [(); core::mem::size_of::<mxt_object>()];
const _: [(); 1] = [(); core::mem::align_of::<mxt_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_object, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(mxt_object, start_address)];
const _: [(); 3] = [(); core::mem::offset_of!(mxt_object, size_minus_one)];
const _: [(); 4] = [(); core::mem::offset_of!(mxt_object, instances_minus_one)];
const _: [(); 5] = [(); core::mem::offset_of!(mxt_object, num_report_ids)];

// module-local | clang sizeof=600 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mxt_vb2_buffer {
    pub vb: vb2_buffer, // offset=0
    pub list: list_head, // offset=584
}
unsafe impl Sync for mxt_vb2_buffer {}
const _: [(); 600] = [(); core::mem::size_of::<mxt_vb2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<mxt_vb2_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(mxt_vb2_buffer, vb)];
const _: [(); 584] = [(); core::mem::offset_of!(mxt_vb2_buffer, list)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct t37_debug {
    _empty: [u8; 0],
}
unsafe impl Sync for t37_debug {}
const _: [(); 0] = [(); core::mem::size_of::<t37_debug>()];
const _: [(); 1] = [(); core::mem::align_of::<t37_debug>()];

// module-local | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct t7_config {
    pub idle: u8, // offset=0
    pub active: u8, // offset=1
}
unsafe impl Sync for t7_config {}
const _: [(); 2] = [(); core::mem::size_of::<t7_config>()];
const _: [(); 1] = [(); core::mem::align_of::<t7_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(t7_config, idle)];
const _: [(); 1] = [(); core::mem::offset_of!(t7_config, active)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct t9_range {
    pub x: u16, // offset=0
    pub y: u16, // offset=2
}
unsafe impl Sync for t9_range {}
const _: [(); 4] = [(); core::mem::size_of::<t9_range>()];
const _: [(); 1] = [(); core::mem::align_of::<t9_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(t9_range, x)];
const _: [(); 2] = [(); core::mem::offset_of!(t9_range, y)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_device {
    _pad_0: [u8; 120],
}
unsafe impl Sync for v4l2_device {}
const _: [(); 120] = [(); core::mem::size_of::<v4l2_device>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_device>()];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct v4l2_pix_format {
    _pad_0: [u8; 48],
}
unsafe impl Sync for v4l2_pix_format {}
const _: [(); 48] = [(); core::mem::size_of::<v4l2_pix_format>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_pix_format>()];

// kernel-abi | clang sizeof=584 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vb2_buffer {
    _pad_0: [u8; 584],
}
unsafe impl Sync for vb2_buffer {}
const _: [(); 584] = [(); core::mem::size_of::<vb2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_buffer>()];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vb2_queue {
    _pad_0: [u8; 352],
}
unsafe impl Sync for vb2_queue {}
const _: [(); 352] = [(); core::mem::size_of::<vb2_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_queue>()];

// kernel-abi | clang sizeof=1232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct video_device {
    _pad_0: [u8; 1232],
}
unsafe impl Sync for video_device {}
const _: [(); 1232] = [(); core::mem::size_of::<video_device>()];
const _: [(); 8] = [(); core::mem::align_of::<video_device>()];

