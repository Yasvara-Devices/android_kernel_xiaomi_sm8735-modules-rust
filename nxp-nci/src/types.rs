// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum chip_types
pub const CHIP_SN1XX: u32 = 1 as u32;
pub const CHIP_SN220: u32 = 2 as u32;
pub const CHIP_SN300: u32 = 211 as u32;
pub const CHIP_UNKNOWN: u32 = 255 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum nfc_state_flags
pub const NFC_STATE_UNKNOWN: u32 = 0 as u32;
pub const NFC_STATE_FW_DWL: u32 = 1 as u32;
pub const NFC_STATE_NCI: u32 = 2 as u32;
pub const NFC_STATE_FW_TEARED: u32 = 4 as u32;

// enum probe_type
pub const PROBE_DEFAULT_STRATEGY: u32 = 0 as u32;
pub const PROBE_PREFER_ASYNCHRONOUS: u32 = 1 as u32;
pub const PROBE_FORCE_SYNCHRONOUS: u32 = 2 as u32;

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 104],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cold_reset {
    pub read_wq: wait_queue_head, // offset=0
    pub cmd_buf: *mut u8, // offset=24
    pub cmd_len: u16, // offset=32
    pub rsp_len: u16, // offset=34
    pub last_src_ese_prot: u8, // offset=36
    pub status: u8, // offset=37
    pub is_crp_en: bool, // offset=38
    pub rsp_pending: bool, // offset=39
    pub is_nfc_enabled: bool, // offset=40
    pub is_nfc_read_pending: bool, // offset=41
    _pad_0: [u8; 6],
}
unsafe impl Sync for cold_reset {}
const _: [(); 48] = [(); core::mem::size_of::<cold_reset>()];
const _: [(); 8] = [(); core::mem::align_of::<cold_reset>()];
const _: [(); 0] = [(); core::mem::offset_of!(cold_reset, read_wq)];
const _: [(); 24] = [(); core::mem::offset_of!(cold_reset, cmd_buf)];
const _: [(); 32] = [(); core::mem::offset_of!(cold_reset, cmd_len)];
const _: [(); 34] = [(); core::mem::offset_of!(cold_reset, rsp_len)];
const _: [(); 36] = [(); core::mem::offset_of!(cold_reset, last_src_ese_prot)];
const _: [(); 37] = [(); core::mem::offset_of!(cold_reset, status)];
const _: [(); 38] = [(); core::mem::offset_of!(cold_reset, is_crp_en)];
const _: [(); 39] = [(); core::mem::offset_of!(cold_reset, rsp_pending)];
const _: [(); 40] = [(); core::mem::offset_of!(cold_reset, is_nfc_enabled)];
const _: [(); 41] = [(); core::mem::offset_of!(cold_reset, is_nfc_read_pending)];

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
    _pad_0: [u8; 28],
    pub probe_type: u32, // offset=36
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 36] = [(); core::mem::offset_of!(device_driver, probe_type)];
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

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ese_cold_reset_arg {
    pub src: u8, // offset=0
    pub sub_cmd: u8, // offset=1
    pub rfu: u16, // offset=2
}
unsafe impl Sync for ese_cold_reset_arg {}
const _: [(); 4] = [(); core::mem::size_of::<ese_cold_reset_arg>()];
const _: [(); 2] = [(); core::mem::align_of::<ese_cold_reset_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(ese_cold_reset_arg, src)];
const _: [(); 1] = [(); core::mem::offset_of!(ese_cold_reset_arg, sub_cmd)];
const _: [(); 2] = [(); core::mem::offset_of!(ese_cold_reset_arg, rfu)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ese_ioctl_arg {
    pub buf: u64, // offset=0
    pub buf_size: u32, // offset=8
    pub r#type: u8, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for ese_ioctl_arg {}
const _: [(); 16] = [(); core::mem::size_of::<ese_ioctl_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<ese_ioctl_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(ese_ioctl_arg, buf)];
const _: [(); 8] = [(); core::mem::offset_of!(ese_ioctl_arg, buf_size)];
const _: [(); 12] = [(); core::mem::offset_of!(ese_ioctl_arg, r#type)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 8],
    pub f_flags: u32, // offset=40
    _pad_2: [u8; 132],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 40] = [(); core::mem::offset_of!(file, f_flags)];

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
    pub flush: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void) -> i32>, // offset=112
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 112] = [(); core::mem::offset_of!(file_operations, flush)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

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
    _pad_0: [u8; 4],
    pub name: [u8; 20], // offset=4
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_1: [u8; 4],
    pub irq: i32, // offset=860
    _pad_2: [u8; 32],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 4] = [(); core::mem::offset_of!(i2c_client, name)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];
const _: [(); 860] = [(); core::mem::offset_of!(i2c_client, irq)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_dev {
    pub client: *mut i2c_client, // offset=0
    pub irq_enabled: bool, // offset=8
    _pad_0: [u8; 3],
    pub irq_enabled_lock: spinlock, // offset=12
    pub irq_wake_up: bool, // offset=16
    _pad_1: [u8; 7],
}
unsafe impl Sync for i2c_dev {}
const _: [(); 24] = [(); core::mem::size_of::<i2c_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_dev, client)];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_dev, irq_enabled)];
const _: [(); 12] = [(); core::mem::offset_of!(i2c_dev, irq_enabled_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_dev, irq_wake_up)];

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

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 528],
    pub i_cdev: *mut cdev, // offset=528
    _pad_1: [u8; 24],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 528] = [(); core::mem::offset_of!(inode, i_cdev)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// module-local | clang sizeof=440 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nfc_dev {
    pub read_wq: wait_queue_head, // offset=0
    pub read_mutex: mutex, // offset=24
    pub write_mutex: mutex, // offset=48
    pub read_kbuf: *mut u8, // offset=72
    pub write_kbuf: *mut u8, // offset=80
    pub dev_ref_mutex: mutex, // offset=88
    pub dev_ref_count: u32, // offset=112
    _pad_0: [u8; 4],
    pub nfc_class: *mut class, // offset=120
    pub nfc_device: *mut device, // offset=128
    pub c_dev: cdev, // offset=136
    pub devno: u32, // offset=240
    pub interface: u8, // offset=244
    pub nfc_state: u8, // offset=245
    pub nfc_ven_enabled: bool, // offset=246
    pub fw_major_version: u8, // offset=247
    pub is_vreg_enabled: bool, // offset=248
    pub is_ese_session_active: bool, // offset=249
    pub release_read: bool, // offset=250
    _pad_1: [u8; 5],
    pub i2c_dev: i2c_dev, // offset=256
    pub configs: platform_configs, // offset=280
    pub cold_reset: cold_reset, // offset=320
    pub reg: *mut regulator, // offset=368
    pub kbuflen: u64, // offset=376
    pub kbuf: *mut u8, // offset=384
    pub nqx_info: nqx_uinfo, // offset=392
    pub secure_zone: bool, // offset=396
    _pad_2: [u8; 3],
    pub ipcl: *mut core::ffi::c_void, // offset=400
    pub nfc_read: Option<unsafe extern "C" fn(*mut nfc_dev, *mut u8, u64, i32) -> i32>, // offset=408
    pub nfc_write: Option<unsafe extern "C" fn(*mut nfc_dev, *const u8, u64, i32) -> i32>, // offset=416
    pub nfc_enable_intr: Option<unsafe extern "C" fn(*mut nfc_dev) -> i32>, // offset=424
    pub nfc_disable_intr: Option<unsafe extern "C" fn(*mut nfc_dev) -> i32>, // offset=432
}
unsafe impl Sync for nfc_dev {}
const _: [(); 440] = [(); core::mem::size_of::<nfc_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<nfc_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(nfc_dev, read_wq)];
const _: [(); 24] = [(); core::mem::offset_of!(nfc_dev, read_mutex)];
const _: [(); 48] = [(); core::mem::offset_of!(nfc_dev, write_mutex)];
const _: [(); 72] = [(); core::mem::offset_of!(nfc_dev, read_kbuf)];
const _: [(); 80] = [(); core::mem::offset_of!(nfc_dev, write_kbuf)];
const _: [(); 88] = [(); core::mem::offset_of!(nfc_dev, dev_ref_mutex)];
const _: [(); 112] = [(); core::mem::offset_of!(nfc_dev, dev_ref_count)];
const _: [(); 120] = [(); core::mem::offset_of!(nfc_dev, nfc_class)];
const _: [(); 128] = [(); core::mem::offset_of!(nfc_dev, nfc_device)];
const _: [(); 136] = [(); core::mem::offset_of!(nfc_dev, c_dev)];
const _: [(); 240] = [(); core::mem::offset_of!(nfc_dev, devno)];
const _: [(); 244] = [(); core::mem::offset_of!(nfc_dev, interface)];
const _: [(); 245] = [(); core::mem::offset_of!(nfc_dev, nfc_state)];
const _: [(); 246] = [(); core::mem::offset_of!(nfc_dev, nfc_ven_enabled)];
const _: [(); 247] = [(); core::mem::offset_of!(nfc_dev, fw_major_version)];
const _: [(); 248] = [(); core::mem::offset_of!(nfc_dev, is_vreg_enabled)];
const _: [(); 249] = [(); core::mem::offset_of!(nfc_dev, is_ese_session_active)];
const _: [(); 250] = [(); core::mem::offset_of!(nfc_dev, release_read)];
const _: [(); 256] = [(); core::mem::offset_of!(nfc_dev, i2c_dev)];
const _: [(); 280] = [(); core::mem::offset_of!(nfc_dev, configs)];
const _: [(); 320] = [(); core::mem::offset_of!(nfc_dev, cold_reset)];
const _: [(); 368] = [(); core::mem::offset_of!(nfc_dev, reg)];
const _: [(); 376] = [(); core::mem::offset_of!(nfc_dev, kbuflen)];
const _: [(); 384] = [(); core::mem::offset_of!(nfc_dev, kbuf)];
const _: [(); 392] = [(); core::mem::offset_of!(nfc_dev, nqx_info)];
const _: [(); 396] = [(); core::mem::offset_of!(nfc_dev, secure_zone)];
const _: [(); 400] = [(); core::mem::offset_of!(nfc_dev, ipcl)];
const _: [(); 408] = [(); core::mem::offset_of!(nfc_dev, nfc_read)];
const _: [(); 416] = [(); core::mem::offset_of!(nfc_dev, nfc_write)];
const _: [(); 424] = [(); core::mem::offset_of!(nfc_dev, nfc_enable_intr)];
const _: [(); 432] = [(); core::mem::offset_of!(nfc_dev, nfc_disable_intr)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nqx_devinfo {
    pub chip_type: u8, // offset=0
    pub rom_version: u8, // offset=1
    pub fw_major: u8, // offset=2
    pub fw_minor: u8, // offset=3
}
unsafe impl Sync for nqx_devinfo {}
const _: [(); 4] = [(); core::mem::size_of::<nqx_devinfo>()];
const _: [(); 1] = [(); core::mem::align_of::<nqx_devinfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(nqx_devinfo, chip_type)];
const _: [(); 1] = [(); core::mem::offset_of!(nqx_devinfo, rom_version)];
const _: [(); 2] = [(); core::mem::offset_of!(nqx_devinfo, fw_major)];
const _: [(); 3] = [(); core::mem::offset_of!(nqx_devinfo, fw_minor)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union nqx_uinfo {
    pub info: nqx_devinfo,
    pub i: u32,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for nqx_uinfo {}
const _: [(); 4] = [(); core::mem::size_of::<nqx_uinfo>()];
const _: [(); 4] = [(); core::mem::align_of::<nqx_uinfo>()];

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

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_configs {
    pub gpio: platform_gpio, // offset=0
    pub ldo: platform_ldo, // offset=16
    _pad_0: [u8; 4],
    pub szone: *const u8, // offset=32
}
unsafe impl Sync for platform_configs {}
const _: [(); 40] = [(); core::mem::size_of::<platform_configs>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_configs>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_configs, gpio)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_configs, ldo)];
const _: [(); 32] = [(); core::mem::offset_of!(platform_configs, szone)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_gpio {
    pub irq: u32, // offset=0
    pub ven: u32, // offset=4
    pub clkreq: u32, // offset=8
    pub dwl_req: u32, // offset=12
}
unsafe impl Sync for platform_gpio {}
const _: [(); 16] = [(); core::mem::size_of::<platform_gpio>()];
const _: [(); 4] = [(); core::mem::align_of::<platform_gpio>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_gpio, irq)];
const _: [(); 4] = [(); core::mem::offset_of!(platform_gpio, ven)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_gpio, clkreq)];
const _: [(); 12] = [(); core::mem::offset_of!(platform_gpio, dwl_req)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_ldo {
    pub vdd_levels: [i32; 2], // offset=0
    pub max_current: i32, // offset=8
}
unsafe impl Sync for platform_ldo {}
const _: [(); 12] = [(); core::mem::size_of::<platform_ldo>()];
const _: [(); 4] = [(); core::mem::align_of::<platform_ldo>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_ldo, vdd_levels)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_ldo, max_current)];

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
    _pad_0: [u8; 44],
    pub flags: u32, // offset=44
    _pad_1: [u8; 3920],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 44] = [(); core::mem::offset_of!(task_struct, flags)];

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

