// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gh_irq_label
pub const GH_IRQ_LABEL_SDE: u32 = 0 as u32;
pub const GH_IRQ_LABEL_TRUSTED_TOUCH_PRIMARY: u32 = 1 as u32;
pub const GH_IRQ_LABEL_TRUSTED_TOUCH_SECONDARY: u32 = 2 as u32;
pub const GH_IRQ_LABEL_TEST_TUIVM: u32 = 3 as u32;
pub const GH_IRQ_LABEL_TEST_OEMVM: u32 = 4 as u32;
pub const GH_IRQ_LABEL_EVA: u32 = 5 as u32;
pub const GH_IRQ_LABEL_MAX: u32 = 6 as u32;

// enum gh_mem_notifier_tag
pub const GH_MEM_NOTIFIER_TAG_DISPLAY: u32 = 0 as u32;
pub const GH_MEM_NOTIFIER_TAG_TOUCH_PRIMARY: u32 = 1 as u32;
pub const GH_MEM_NOTIFIER_TAG_TOUCH_SECONDARY: u32 = 2 as u32;
pub const GH_MEM_NOTIFIER_TAG_TLMM: u32 = 3 as u32;
pub const GH_MEM_NOTIFIER_TAG_TEST_TLMM: u32 = 4 as u32;
pub const GH_MEM_NOTIFIER_TAG_TEST_TUIVM: u32 = 5 as u32;
pub const GH_MEM_NOTIFIER_TAG_TEST_OEMVM: u32 = 6 as u32;
pub const GH_MEM_NOTIFIER_TAG_EVA: u32 = 7 as u32;
pub const GH_MEM_NOTIFIER_TAG_MEM_BUF: u32 = 8 as u32;
pub const GH_MEM_NOTIFIER_TAG_MAX: u32 = 9 as u32;

// enum gh_vm_names
pub const GH_SELF_VM: u32 = 0 as u32;
pub const GH_PRIMARY_VM: u32 = 1 as u32;
pub const GH_TRUSTED_VM: u32 = 2 as u32;
pub const GH_CPUSYS_VM: u32 = 3 as u32;
pub const GH_OEM_VM: u32 = 4 as u32;
pub const GH_VM_MAX: u32 = 5 as u32;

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
pub struct __anon_rec_956cb29a03ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_956cb29a03ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_956cb29a03ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_956cb29a03ac>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_956cb2a6c3df {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_956cb2a6c3df {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_956cb2a6c3df>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_956cb2a6c3df>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_be6cb65c8e2e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_be6cb65c8e2e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_be6cb65c8e2e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_be6cb65c8e2e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_be6cb6607705 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_be6cb6607705 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_be6cb6607705>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_be6cb6607705>()];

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
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct atomic_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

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

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=2864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct drm_panel {
    _pad_0: [u8; 2864],
}
unsafe impl Sync for drm_panel {}
const _: [(); 2864] = [(); core::mem::size_of::<drm_panel>()];
const _: [(); 8] = [(); core::mem::align_of::<drm_panel>()];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_acl_desc {
    pub n_acl_entries: u32, // offset=0
    pub acl_entries: [gh_acl_entry; 0], // offset=4
}
unsafe impl Sync for gh_acl_desc {}
const _: [(); 4] = [(); core::mem::size_of::<gh_acl_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_acl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_acl_desc, n_acl_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(gh_acl_desc, acl_entries)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_acl_entry {
    pub vmid: u16, // offset=0
    pub perms: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for gh_acl_entry {}
const _: [(); 4] = [(); core::mem::size_of::<gh_acl_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_acl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_acl_entry, vmid)];
const _: [(); 2] = [(); core::mem::offset_of!(gh_acl_entry, perms)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_mem_attr_desc {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gh_mem_attr_desc {}
const _: [(); 4] = [(); core::mem::size_of::<gh_mem_attr_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_mem_attr_desc>()];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_notify_vmid_desc {
    pub n_vmid_entries: u16, // offset=0
    _pad_0: [u8; 2],
    pub vmid_entries: [gh_notify_vmid_entry; 0], // offset=4
}
unsafe impl Sync for gh_notify_vmid_desc {}
const _: [(); 4] = [(); core::mem::size_of::<gh_notify_vmid_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_notify_vmid_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_notify_vmid_desc, n_vmid_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(gh_notify_vmid_desc, vmid_entries)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_notify_vmid_entry {
    pub vmid: u16, // offset=0
    _pad_0: [u8; 2],
}
unsafe impl Sync for gh_notify_vmid_entry {}
const _: [(); 4] = [(); core::mem::size_of::<gh_notify_vmid_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_notify_vmid_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_notify_vmid_entry, vmid)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_rm_notif_mem_released_payload {
    pub mem_handle: u32, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for gh_rm_notif_mem_released_payload {}
const _: [(); 12] = [(); core::mem::size_of::<gh_rm_notif_mem_released_payload>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_rm_notif_mem_released_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_rm_notif_mem_released_payload, mem_handle)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gh_sgl_desc {
    pub n_sgl_entries: u32, // offset=0
    _pad_0: [u8; 2],
    pub sgl_entries: [gh_sgl_entry; 0], // offset=6
    _pad_1: [u8; 2],
}
unsafe impl Sync for gh_sgl_desc {}
const _: [(); 8] = [(); core::mem::size_of::<gh_sgl_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<gh_sgl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_sgl_desc, n_sgl_entries)];
const _: [(); 6] = [(); core::mem::offset_of!(gh_sgl_desc, sgl_entries)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_sgl_entry {
    pub ipa_base: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for gh_sgl_entry {}
const _: [(); 16] = [(); core::mem::size_of::<gh_sgl_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_sgl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_sgl_entry, ipa_base)];
const _: [(); 8] = [(); core::mem::offset_of!(gh_sgl_entry, size)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 112],
    pub dev: device, // offset=112
    _pad_1: [u8; 192],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];
const _: [(); 112] = [(); core::mem::offset_of!(i2c_adapter, dev)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 24],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_1: [u8; 40],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kset {
    _pad_0: [u8; 24],
    pub kobj: kobject, // offset=24
    _pad_1: [u8; 8],
}
unsafe impl Sync for kset {}
const _: [(); 96] = [(); core::mem::size_of::<kset>()];
const _: [(); 8] = [(); core::mem::align_of::<kset>()];
const _: [(); 24] = [(); core::mem::offset_of!(kset, kobj)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kset_uevent_ops {
    _pad_0: [u8; 24],
}
unsafe impl Sync for kset_uevent_ops {}
const _: [(); 24] = [(); core::mem::size_of::<kset_uevent_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kset_uevent_ops>()];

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

// module-local | clang sizeof=464 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_data {
    pub client: *mut i2c_client, // offset=0
    pub spi: *mut spi_device, // offset=8
    pub dev: *mut device, // offset=16
    pub dp: *mut device_node, // offset=24
    pub vendor_data: *mut core::ffi::c_void, // offset=32
    pub bus_type: u32, // offset=40
    pub client_type: u32, // offset=44
    pub panel: *mut drm_panel, // offset=48
    pub ts_workqueue: *mut workqueue_struct, // offset=56
    pub resume_work: work_struct, // offset=64
    pub suspend_work: work_struct, // offset=96
    pub schedule_suspend: bool, // offset=128
    pub schedule_resume: bool, // offset=129
    _pad_0: [u8; 6],
    pub notifier_cookie: *mut core::ffi::c_void, // offset=136
    pub vdd: *mut regulator, // offset=144
    pub avdd: *mut regulator, // offset=152
    pub irq_gpio: u32, // offset=160
    pub irq_gpio_flags: u32, // offset=164
    pub reset_gpio: u32, // offset=168
    pub reset_gpio_flags: u32, // offset=172
    pub irq: i32, // offset=176
    pub irq_accept_flags: u32, // offset=180
    pub irq_disabled: bool, // offset=184
    pub power_disabled: bool, // offset=185
    _pad_1: [u8; 6],
    pub transition_lock: mutex, // offset=192
    pub suspended: bool, // offset=216
    _pad_2: [u8; 7],
    pub vendor_ops: qts_vendor_callback_ops, // offset=224
    pub tui_supported: bool, // offset=336
    _pad_3: [u8; 7],
    pub vm_info: *mut trusted_touch_vm_info, // offset=344
    pub qts_clk_io_ctrl_mutex: mutex, // offset=352
    pub touch_environment: *const u8, // offset=376
    pub trusted_touch_powerdown: completion, // offset=384
    pub core_clk: *mut clk, // offset=416
    pub iface_clk: *mut clk, // offset=424
    pub trusted_touch_initialized: atomic_t, // offset=432
    pub trusted_touch_enabled: atomic_t, // offset=436
    pub trusted_touch_transition: atomic_t, // offset=440
    pub trusted_touch_event: atomic_t, // offset=444
    pub trusted_touch_abort_status: atomic_t, // offset=448
    pub delayed_tvm_probe_pending: atomic_t, // offset=452
    pub delayed_pvm_probe_pending: atomic_t, // offset=456
    pub trusted_touch_mode: atomic_t, // offset=460
}
unsafe impl Sync for qts_data {}
const _: [(); 464] = [(); core::mem::size_of::<qts_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_data, spi)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_data, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(qts_data, dp)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_data, vendor_data)];
const _: [(); 40] = [(); core::mem::offset_of!(qts_data, bus_type)];
const _: [(); 44] = [(); core::mem::offset_of!(qts_data, client_type)];
const _: [(); 48] = [(); core::mem::offset_of!(qts_data, panel)];
const _: [(); 56] = [(); core::mem::offset_of!(qts_data, ts_workqueue)];
const _: [(); 64] = [(); core::mem::offset_of!(qts_data, resume_work)];
const _: [(); 96] = [(); core::mem::offset_of!(qts_data, suspend_work)];
const _: [(); 128] = [(); core::mem::offset_of!(qts_data, schedule_suspend)];
const _: [(); 129] = [(); core::mem::offset_of!(qts_data, schedule_resume)];
const _: [(); 136] = [(); core::mem::offset_of!(qts_data, notifier_cookie)];
const _: [(); 144] = [(); core::mem::offset_of!(qts_data, vdd)];
const _: [(); 152] = [(); core::mem::offset_of!(qts_data, avdd)];
const _: [(); 160] = [(); core::mem::offset_of!(qts_data, irq_gpio)];
const _: [(); 164] = [(); core::mem::offset_of!(qts_data, irq_gpio_flags)];
const _: [(); 168] = [(); core::mem::offset_of!(qts_data, reset_gpio)];
const _: [(); 172] = [(); core::mem::offset_of!(qts_data, reset_gpio_flags)];
const _: [(); 176] = [(); core::mem::offset_of!(qts_data, irq)];
const _: [(); 180] = [(); core::mem::offset_of!(qts_data, irq_accept_flags)];
const _: [(); 184] = [(); core::mem::offset_of!(qts_data, irq_disabled)];
const _: [(); 185] = [(); core::mem::offset_of!(qts_data, power_disabled)];
const _: [(); 192] = [(); core::mem::offset_of!(qts_data, transition_lock)];
const _: [(); 216] = [(); core::mem::offset_of!(qts_data, suspended)];
const _: [(); 224] = [(); core::mem::offset_of!(qts_data, vendor_ops)];
const _: [(); 336] = [(); core::mem::offset_of!(qts_data, tui_supported)];
const _: [(); 344] = [(); core::mem::offset_of!(qts_data, vm_info)];
const _: [(); 352] = [(); core::mem::offset_of!(qts_data, qts_clk_io_ctrl_mutex)];
const _: [(); 376] = [(); core::mem::offset_of!(qts_data, touch_environment)];
const _: [(); 384] = [(); core::mem::offset_of!(qts_data, trusted_touch_powerdown)];
const _: [(); 416] = [(); core::mem::offset_of!(qts_data, core_clk)];
const _: [(); 424] = [(); core::mem::offset_of!(qts_data, iface_clk)];
const _: [(); 432] = [(); core::mem::offset_of!(qts_data, trusted_touch_initialized)];
const _: [(); 436] = [(); core::mem::offset_of!(qts_data, trusted_touch_enabled)];
const _: [(); 440] = [(); core::mem::offset_of!(qts_data, trusted_touch_transition)];
const _: [(); 444] = [(); core::mem::offset_of!(qts_data, trusted_touch_event)];
const _: [(); 448] = [(); core::mem::offset_of!(qts_data, trusted_touch_abort_status)];
const _: [(); 452] = [(); core::mem::offset_of!(qts_data, delayed_tvm_probe_pending)];
const _: [(); 456] = [(); core::mem::offset_of!(qts_data, delayed_pvm_probe_pending)];
const _: [(); 460] = [(); core::mem::offset_of!(qts_data, trusted_touch_mode)];

// module-local | clang sizeof=960 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_data_entries {
    pub qts_kset: *mut kset, // offset=0
    pub info: [qts_data; 2], // offset=8
    pub qts_data_entries_lock: mutex, // offset=936
}
unsafe impl Sync for qts_data_entries {}
const _: [(); 960] = [(); core::mem::size_of::<qts_data_entries>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_data_entries>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_data_entries, qts_kset)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_data_entries, info)];
const _: [(); 936] = [(); core::mem::offset_of!(qts_data_entries, qts_data_entries_lock)];

// module-local | clang sizeof=112 align=8 packed=false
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

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qts_vendor_data {
    pub client: *mut i2c_client, // offset=0
    pub spi: *mut spi_device, // offset=8
    pub vendor_data: *mut core::ffi::c_void, // offset=16
    pub notifier_cookie: *mut core::ffi::c_void, // offset=24
    pub qts_vendor_ops: qts_vendor_callback_ops, // offset=32
    pub client_type: u32, // offset=144
    pub bus_type: u32, // offset=148
    pub schedule_suspend: bool, // offset=152
    pub schedule_resume: bool, // offset=153
    _pad_0: [u8; 2],
    pub irq_gpio_flags: u32, // offset=156
    pub irq_gpio: u32, // offset=160
    pub reset_gpio: u32, // offset=164
}
unsafe impl Sync for qts_vendor_data {}
const _: [(); 168] = [(); core::mem::size_of::<qts_vendor_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qts_vendor_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qts_vendor_data, client)];
const _: [(); 8] = [(); core::mem::offset_of!(qts_vendor_data, spi)];
const _: [(); 16] = [(); core::mem::offset_of!(qts_vendor_data, vendor_data)];
const _: [(); 24] = [(); core::mem::offset_of!(qts_vendor_data, notifier_cookie)];
const _: [(); 32] = [(); core::mem::offset_of!(qts_vendor_data, qts_vendor_ops)];
const _: [(); 144] = [(); core::mem::offset_of!(qts_vendor_data, client_type)];
const _: [(); 148] = [(); core::mem::offset_of!(qts_vendor_data, bus_type)];
const _: [(); 152] = [(); core::mem::offset_of!(qts_vendor_data, schedule_suspend)];
const _: [(); 153] = [(); core::mem::offset_of!(qts_vendor_data, schedule_resume)];
const _: [(); 156] = [(); core::mem::offset_of!(qts_vendor_data, irq_gpio_flags)];
const _: [(); 160] = [(); core::mem::offset_of!(qts_vendor_data, irq_gpio)];
const _: [(); 164] = [(); core::mem::offset_of!(qts_vendor_data, reset_gpio)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// kernel-abi | clang sizeof=1456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_controller {
    pub dev: device, // offset=0
    _pad_0: [u8; 632],
}
unsafe impl Sync for spi_controller {}
const _: [(); 1456] = [(); core::mem::size_of::<spi_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_controller>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_controller, dev)];

// kernel-abi | clang sizeof=1008 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spi_device {
    pub dev: device, // offset=0
    pub controller: *mut spi_controller, // offset=824
    _pad_0: [u8; 176],
}
unsafe impl Sync for spi_device {}
const _: [(); 1008] = [(); core::mem::size_of::<spi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spi_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(spi_device, controller)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct trusted_touch_vm_info {
    pub irq_label: u32, // offset=0
    pub mem_tag: u32, // offset=4
    pub vm_name: u32, // offset=8
    _pad_0: [u8; 4],
    pub trusted_touch_type: *const u8, // offset=16
    pub hw_irq: u32, // offset=24
    pub vm_mem_handle: u32, // offset=28
    pub iomem_bases: *mut u32, // offset=32
    pub iomem_sizes: *mut u32, // offset=40
    pub iomem_list_size: u32, // offset=48
    _pad_1: [u8; 4],
    pub mem_cookie: *mut core::ffi::c_void, // offset=56
    pub vm_state: atomic_t, // offset=64
    _pad_2: [u8; 4],
}
unsafe impl Sync for trusted_touch_vm_info {}
const _: [(); 72] = [(); core::mem::size_of::<trusted_touch_vm_info>()];
const _: [(); 8] = [(); core::mem::align_of::<trusted_touch_vm_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(trusted_touch_vm_info, irq_label)];
const _: [(); 4] = [(); core::mem::offset_of!(trusted_touch_vm_info, mem_tag)];
const _: [(); 8] = [(); core::mem::offset_of!(trusted_touch_vm_info, vm_name)];
const _: [(); 16] = [(); core::mem::offset_of!(trusted_touch_vm_info, trusted_touch_type)];
const _: [(); 24] = [(); core::mem::offset_of!(trusted_touch_vm_info, hw_irq)];
const _: [(); 28] = [(); core::mem::offset_of!(trusted_touch_vm_info, vm_mem_handle)];
const _: [(); 32] = [(); core::mem::offset_of!(trusted_touch_vm_info, iomem_bases)];
const _: [(); 40] = [(); core::mem::offset_of!(trusted_touch_vm_info, iomem_sizes)];
const _: [(); 48] = [(); core::mem::offset_of!(trusted_touch_vm_info, iomem_list_size)];
const _: [(); 56] = [(); core::mem::offset_of!(trusted_touch_vm_info, mem_cookie)];
const _: [(); 64] = [(); core::mem::offset_of!(trusted_touch_vm_info, vm_state)];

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

