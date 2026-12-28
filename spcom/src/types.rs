// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum spcom_cmd_id
pub const SPCOM_CMD_LOAD_APP: u32 = 1280262468 as u32;
pub const SPCOM_CMD_RESET_SP: u32 = 1380275028 as u32;
pub const SPCOM_CMD_SEND: u32 = 1397050948 as u32;
pub const SPCOM_CMD_SEND_MODIFIED: u32 = 1397638221 as u32;
pub const SPCOM_CMD_LOCK_ION_BUF: u32 = 1280262987 as u32;
pub const SPCOM_CMD_UNLOCK_ION_BUF: u32 = 1431061323 as u32;
pub const SPCOM_CMD_FSSR: u32 = 1179865938 as u32;
pub const SPCOM_CMD_CREATE_CHANNEL: u32 = 1129465172 as u32;
pub const SPCOM_CMD_ENABLE_SSR: u32 = 1163088722 as u32;
pub const SPCOM_CMD_RESTART_SP: u32 = 1381192786 as u32;

// enum spcom_poll_cmd_id
pub const SPCOM_LINK_STATE_REQ: u32 = 0 as u32;
pub const SPCOM_CH_CONN_STATE_REQ: u32 = 1 as u32;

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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    _pad_1: [u8; 32],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 56],
    pub d_shortname: shortname_store, // offset=56
    _pad_1: [u8; 96],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];
const _: [(); 56] = [(); core::mem::offset_of!(dentry, d_shortname)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_attribute {
    _pad_0: [u8; 32],
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 232],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_info {
    pub fd: i32, // offset=0
    _pad_0: [u8; 4],
    pub handle: *mut dma_buf, // offset=8
    pub attach: *mut dma_buf_attachment, // offset=16
    pub sg: *mut sg_table, // offset=24
    pub owner_pid: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for dma_buf_info {}
const _: [(); 40] = [(); core::mem::size_of::<dma_buf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf_info, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_info, handle)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_buf_info, attach)];
const _: [(); 24] = [(); core::mem::offset_of!(dma_buf_info, sg)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_buf_info, owner_pid)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 32],
    pub f_path: path, // offset=64
    _pad_2: [u8; 96],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 64] = [(); core::mem::offset_of!(file, f_path)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 24],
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
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct path {
    _pad_0: [u8; 8],
    pub dentry: *mut dentry, // offset=8
}
unsafe impl Sync for path {}
const _: [(); 16] = [(); core::mem::size_of::<path>()];
const _: [(); 8] = [(); core::mem::align_of::<path>()];
const _: [(); 8] = [(); core::mem::offset_of!(path, dentry)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 16],
    pub value: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 80],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];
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

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_device {
    pub dev: device, // offset=0
    pub id: rpmsg_device_id, // offset=824
    _pad_0: [u8; 8],
    pub ept: *mut rpmsg_endpoint, // offset=872
    _pad_1: [u8; 16],
}
unsafe impl Sync for rpmsg_device {}
const _: [(); 896] = [(); core::mem::size_of::<rpmsg_device>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(rpmsg_device, id)];
const _: [(); 872] = [(); core::mem::offset_of!(rpmsg_device, ept)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rpmsg_device_id {
    pub name: [u8; 32], // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for rpmsg_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<rpmsg_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device_id, name)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_driver {
    pub drv: device_driver, // offset=0
    pub id_table: *const rpmsg_device_id, // offset=152
    pub probe: Option<unsafe extern "C" fn(*mut rpmsg_device) -> i32>, // offset=160
    pub remove: Option<unsafe extern "C" fn(*mut rpmsg_device)>, // offset=168
    pub callback: Option<unsafe extern "C" fn(*mut rpmsg_device, *mut core::ffi::c_void, i32, *mut core::ffi::c_void, u32) -> i32>, // offset=176
    _pad_0: [u8; 8],
}
unsafe impl Sync for rpmsg_driver {}
const _: [(); 192] = [(); core::mem::size_of::<rpmsg_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_driver, drv)];
const _: [(); 152] = [(); core::mem::offset_of!(rpmsg_driver, id_table)];
const _: [(); 160] = [(); core::mem::offset_of!(rpmsg_driver, probe)];
const _: [(); 168] = [(); core::mem::offset_of!(rpmsg_driver, remove)];
const _: [(); 176] = [(); core::mem::offset_of!(rpmsg_driver, callback)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rpmsg_endpoint {
    _pad_0: [u8; 80],
}
unsafe impl Sync for rpmsg_endpoint {}
const _: [(); 80] = [(); core::mem::size_of::<rpmsg_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_endpoint>()];

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rproc {
    _pad_0: [u8; 1360],
}
unsafe impl Sync for rproc {}
const _: [(); 1360] = [(); core::mem::size_of::<rproc>()];
const _: [(); 8] = [(); core::mem::align_of::<rproc>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rx_buff_list {
    pub list: list_head, // offset=0
    pub rpmsg_rx_buf: *mut core::ffi::c_void, // offset=16
    pub rx_buf_size: i32, // offset=24
    _pad_0: [u8; 4],
    pub ch: *mut spcom_channel, // offset=32
}
unsafe impl Sync for rx_buff_list {}
const _: [(); 40] = [(); core::mem::size_of::<rx_buff_list>()];
const _: [(); 8] = [(); core::mem::align_of::<rx_buff_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(rx_buff_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(rx_buff_list, rpmsg_rx_buf)];
const _: [(); 24] = [(); core::mem::offset_of!(rx_buff_list, rx_buf_size)];
const _: [(); 32] = [(); core::mem::offset_of!(rx_buff_list, ch)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 16],
    pub dma_address: u64, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union shortname_store {
    pub string: [u8; 40],
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for shortname_store {}
const _: [(); 40] = [(); core::mem::size_of::<shortname_store>()];
const _: [(); 8] = [(); core::mem::align_of::<shortname_store>()];

// module-local | clang sizeof=1736 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_channel {
    pub name: [u8; 32], // offset=0
    pub lock: mutex, // offset=32
    pub txn_id: u32, // offset=56
    pub is_server: bool, // offset=60
    pub comm_role_undefined: bool, // offset=61
    _pad_0: [u8; 2],
    pub response_timeout_msec: u32, // offset=64
    _pad_1: [u8; 4],
    pub cdev: *mut cdev, // offset=72
    pub dev: *mut device, // offset=80
    pub attr: device_attribute, // offset=88
    pub devt: u32, // offset=120
    _pad_2: [u8; 4],
    pub rpdrv: *mut rpmsg_driver, // offset=128
    pub rpdev: *mut rpmsg_device, // offset=136
    pub rx_done: completion, // offset=144
    pub connect: completion, // offset=176
    pub is_busy: bool, // offset=208
    pub is_sharable: bool, // offset=209
    _pad_3: [u8; 2],
    pub max_clients: u32, // offset=212
    pub active_pid: u32, // offset=216
    pub num_clients: u8, // offset=220
    _pad_4: [u8; 3],
    pub shared_sync_lock: mutex, // offset=224
    pub pid: [u32; 5], // offset=248
    pub rpmsg_abort: bool, // offset=268
    _pad_5: [u8; 3],
    pub actual_rx_size: u64, // offset=272
    pub rpmsg_rx_buf: *mut core::ffi::c_void, // offset=280
    pub rx_buf_txn_id: u32, // offset=288
    _pad_6: [u8; 4],
    pub dmabuf_array: [dma_buf_info; 36], // offset=296
}
unsafe impl Sync for spcom_channel {}
const _: [(); 1736] = [(); core::mem::size_of::<spcom_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<spcom_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_channel, name)];
const _: [(); 32] = [(); core::mem::offset_of!(spcom_channel, lock)];
const _: [(); 56] = [(); core::mem::offset_of!(spcom_channel, txn_id)];
const _: [(); 60] = [(); core::mem::offset_of!(spcom_channel, is_server)];
const _: [(); 61] = [(); core::mem::offset_of!(spcom_channel, comm_role_undefined)];
const _: [(); 64] = [(); core::mem::offset_of!(spcom_channel, response_timeout_msec)];
const _: [(); 72] = [(); core::mem::offset_of!(spcom_channel, cdev)];
const _: [(); 80] = [(); core::mem::offset_of!(spcom_channel, dev)];
const _: [(); 88] = [(); core::mem::offset_of!(spcom_channel, attr)];
const _: [(); 120] = [(); core::mem::offset_of!(spcom_channel, devt)];
const _: [(); 128] = [(); core::mem::offset_of!(spcom_channel, rpdrv)];
const _: [(); 136] = [(); core::mem::offset_of!(spcom_channel, rpdev)];
const _: [(); 144] = [(); core::mem::offset_of!(spcom_channel, rx_done)];
const _: [(); 176] = [(); core::mem::offset_of!(spcom_channel, connect)];
const _: [(); 208] = [(); core::mem::offset_of!(spcom_channel, is_busy)];
const _: [(); 209] = [(); core::mem::offset_of!(spcom_channel, is_sharable)];
const _: [(); 212] = [(); core::mem::offset_of!(spcom_channel, max_clients)];
const _: [(); 216] = [(); core::mem::offset_of!(spcom_channel, active_pid)];
const _: [(); 220] = [(); core::mem::offset_of!(spcom_channel, num_clients)];
const _: [(); 224] = [(); core::mem::offset_of!(spcom_channel, shared_sync_lock)];
const _: [(); 248] = [(); core::mem::offset_of!(spcom_channel, pid)];
const _: [(); 268] = [(); core::mem::offset_of!(spcom_channel, rpmsg_abort)];
const _: [(); 272] = [(); core::mem::offset_of!(spcom_channel, actual_rx_size)];
const _: [(); 280] = [(); core::mem::offset_of!(spcom_channel, rpmsg_rx_buf)];
const _: [(); 288] = [(); core::mem::offset_of!(spcom_channel, rx_buf_txn_id)];
const _: [(); 296] = [(); core::mem::offset_of!(spcom_channel, dmabuf_array)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_client {
    pub ch: *mut spcom_channel, // offset=0
}
unsafe impl Sync for spcom_client {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_client>()];
const _: [(); 8] = [(); core::mem::align_of::<spcom_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_client, ch)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_control_channel_info {
    pub pid: u32, // offset=0
    pub ref_cnt: u32, // offset=4
}
unsafe impl Sync for spcom_control_channel_info {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_control_channel_info>()];
const _: [(); 4] = [(); core::mem::align_of::<spcom_control_channel_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_control_channel_info, pid)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_control_channel_info, ref_cnt)];

// module-local | clang sizeof=57120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_device {
    pub predefined_ch_name: [[u8; 32]; 32], // offset=0
    pub cdev: cdev, // offset=1024
    pub device_no: u32, // offset=1128
    _pad_0: [u8; 4],
    pub driver_class: *mut class, // offset=1136
    pub class_dev: *mut device, // offset=1144
    pub pdev: *mut platform_device, // offset=1152
    pub ws: *mut wakeup_source, // offset=1160
    pub channels: [spcom_channel; 32], // offset=1168
    pub chdev_count: u32, // offset=56720
    _pad_1: [u8; 4],
    pub chdev_count_lock: mutex, // offset=56728
    pub ch_list_lock: mutex, // offset=56752
    pub rpmsg_state_change: completion, // offset=56776
    pub rpmsg_dev_count: atomic_t, // offset=56808
    pub remove_in_progress: atomic_t, // offset=56812
    pub rx_list_head: list_head, // offset=56816
    pub rx_lock: spinlock, // offset=56832
    pub nvm_ion_fd: i32, // offset=56836
    pub rmb_error: u32, // offset=56840
    pub subsys_req: atomic_t, // offset=56844
    pub spss_rproc: *mut rproc, // offset=56848
    pub rproc_prop: *mut property, // offset=56856
    pub control_channels: [spcom_control_channel_info; 32], // offset=56864
}
unsafe impl Sync for spcom_device {}
const _: [(); 57120] = [(); core::mem::size_of::<spcom_device>()];
const _: [(); 8] = [(); core::mem::align_of::<spcom_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_device, predefined_ch_name)];
const _: [(); 1024] = [(); core::mem::offset_of!(spcom_device, cdev)];
const _: [(); 1128] = [(); core::mem::offset_of!(spcom_device, device_no)];
const _: [(); 1136] = [(); core::mem::offset_of!(spcom_device, driver_class)];
const _: [(); 1144] = [(); core::mem::offset_of!(spcom_device, class_dev)];
const _: [(); 1152] = [(); core::mem::offset_of!(spcom_device, pdev)];
const _: [(); 1160] = [(); core::mem::offset_of!(spcom_device, ws)];
const _: [(); 1168] = [(); core::mem::offset_of!(spcom_device, channels)];
const _: [(); 56720] = [(); core::mem::offset_of!(spcom_device, chdev_count)];
const _: [(); 56728] = [(); core::mem::offset_of!(spcom_device, chdev_count_lock)];
const _: [(); 56752] = [(); core::mem::offset_of!(spcom_device, ch_list_lock)];
const _: [(); 56776] = [(); core::mem::offset_of!(spcom_device, rpmsg_state_change)];
const _: [(); 56808] = [(); core::mem::offset_of!(spcom_device, rpmsg_dev_count)];
const _: [(); 56812] = [(); core::mem::offset_of!(spcom_device, remove_in_progress)];
const _: [(); 56816] = [(); core::mem::offset_of!(spcom_device, rx_list_head)];
const _: [(); 56832] = [(); core::mem::offset_of!(spcom_device, rx_lock)];
const _: [(); 56836] = [(); core::mem::offset_of!(spcom_device, nvm_ion_fd)];
const _: [(); 56840] = [(); core::mem::offset_of!(spcom_device, rmb_error)];
const _: [(); 56844] = [(); core::mem::offset_of!(spcom_device, subsys_req)];
const _: [(); 56848] = [(); core::mem::offset_of!(spcom_device, spss_rproc)];
const _: [(); 56856] = [(); core::mem::offset_of!(spcom_device, rproc_prop)];
const _: [(); 56864] = [(); core::mem::offset_of!(spcom_device, control_channels)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_dma_buf_info {
    pub fd: i32, // offset=0
    pub offset: u32, // offset=4
}
unsafe impl Sync for spcom_dma_buf_info {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_dma_buf_info>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_dma_buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_dma_buf_info, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_dma_buf_info, offset)];

// module-local | clang sizeof=72 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union spcom_ioctl_arg {
    pub poll: spcom_poll_param,
    pub poll_event: spcom_ioctl_poll_event,
    pub channel: spcom_ioctl_ch,
    pub message: spcom_ioctl_message,
    pub modified_message: spcom_ioctl_modified_message,
    pub next_req_size: spcom_ioctl_next_request_size,
    pub dmabuf_lock: spcom_ioctl_dmabuf_lock,
    pub _kforge_size_pad: [u8; 72],
}
unsafe impl Sync for spcom_ioctl_arg {}
const _: [(); 72] = [(); core::mem::size_of::<spcom_ioctl_arg>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_arg>()];

// kernel-abi | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_ch {
    pub ch_name: [u8; 32], // offset=0
}
unsafe impl Sync for spcom_ioctl_ch {}
const _: [(); 32] = [(); core::mem::size_of::<spcom_ioctl_ch>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_ch>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_ch, ch_name)];

// kernel-abi | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_dmabuf_lock {
    pub ch_name: [u8; 32], // offset=0
    pub fd: i32, // offset=32
    pub padding: u32, // offset=36
}
unsafe impl Sync for spcom_ioctl_dmabuf_lock {}
const _: [(); 40] = [(); core::mem::size_of::<spcom_ioctl_dmabuf_lock>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_dmabuf_lock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_dmabuf_lock, ch_name)];
const _: [(); 32] = [(); core::mem::offset_of!(spcom_ioctl_dmabuf_lock, fd)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_ioctl_dmabuf_lock, padding)];

// kernel-abi | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_message {
    pub ch_name: [u8; 32], // offset=0
    pub timeout_msec: u32, // offset=32
    pub buffer_size: u32, // offset=36
    pub buffer: [u8; 0], // offset=40
}
unsafe impl Sync for spcom_ioctl_message {}
const _: [(); 40] = [(); core::mem::size_of::<spcom_ioctl_message>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_message>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_message, ch_name)];
const _: [(); 32] = [(); core::mem::offset_of!(spcom_ioctl_message, timeout_msec)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_ioctl_message, buffer_size)];
const _: [(); 40] = [(); core::mem::offset_of!(spcom_ioctl_message, buffer)];

// kernel-abi | clang sizeof=72 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_modified_message {
    pub ch_name: [u8; 32], // offset=0
    pub timeout_msec: u32, // offset=32
    pub buffer_size: u32, // offset=36
    pub info: [spcom_dma_buf_info; 4], // offset=40
    pub buffer: [u8; 0], // offset=72
}
unsafe impl Sync for spcom_ioctl_modified_message {}
const _: [(); 72] = [(); core::mem::size_of::<spcom_ioctl_modified_message>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_modified_message>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_modified_message, ch_name)];
const _: [(); 32] = [(); core::mem::offset_of!(spcom_ioctl_modified_message, timeout_msec)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_ioctl_modified_message, buffer_size)];
const _: [(); 40] = [(); core::mem::offset_of!(spcom_ioctl_modified_message, info)];
const _: [(); 72] = [(); core::mem::offset_of!(spcom_ioctl_modified_message, buffer)];

// kernel-abi | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_next_request_size {
    pub ch_name: [u8; 32], // offset=0
    pub size: u32, // offset=32
    pub padding: u32, // offset=36
}
unsafe impl Sync for spcom_ioctl_next_request_size {}
const _: [(); 40] = [(); core::mem::size_of::<spcom_ioctl_next_request_size>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_next_request_size>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_next_request_size, ch_name)];
const _: [(); 32] = [(); core::mem::offset_of!(spcom_ioctl_next_request_size, size)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_ioctl_next_request_size, padding)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_ioctl_poll_event {
    pub event_id: u32, // offset=0
    pub wait: u32, // offset=4
    pub retval: i32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for spcom_ioctl_poll_event {}
const _: [(); 16] = [(); core::mem::size_of::<spcom_ioctl_poll_event>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_ioctl_poll_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ioctl_poll_event, event_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_ioctl_poll_event, wait)];
const _: [(); 8] = [(); core::mem::offset_of!(spcom_ioctl_poll_event, retval)];
const _: [(); 12] = [(); core::mem::offset_of!(spcom_ioctl_poll_event, padding)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_ion_info {
    pub fd: i32, // offset=0
    pub buf_offset: u32, // offset=4
}
unsafe impl Sync for spcom_ion_info {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_ion_info>()];
const _: [(); 4] = [(); core::mem::align_of::<spcom_ion_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_ion_info, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_ion_info, buf_offset)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_msg_hdr {
    pub reserved: u32, // offset=0
    pub txn_id: u32, // offset=4
    pub buf: [u8; 0], // offset=8
}
unsafe impl Sync for spcom_msg_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_msg_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_msg_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_msg_hdr, reserved)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_msg_hdr, txn_id)];
const _: [(); 8] = [(); core::mem::offset_of!(spcom_msg_hdr, buf)];

// kernel-abi | clang sizeof=9 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_poll_param {
    pub wait: bool, // offset=0
    pub cmd_id: u32, // offset=1
    pub retval: i32, // offset=5
}
unsafe impl Sync for spcom_poll_param {}
const _: [(); 9] = [(); core::mem::size_of::<spcom_poll_param>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_poll_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_poll_param, wait)];
const _: [(); 1] = [(); core::mem::offset_of!(spcom_poll_param, cmd_id)];
const _: [(); 5] = [(); core::mem::offset_of!(spcom_poll_param, retval)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_send_command {
    _pad_0: [u8; 4],
    pub timeout_msec: u32, // offset=4
    pub buf_size: u32, // offset=8
    pub buf: [u8; 0], // offset=12
}
unsafe impl Sync for spcom_send_command {}
const _: [(); 12] = [(); core::mem::size_of::<spcom_send_command>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_send_command>()];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_send_command, timeout_msec)];
const _: [(); 8] = [(); core::mem::offset_of!(spcom_send_command, buf_size)];
const _: [(); 12] = [(); core::mem::offset_of!(spcom_send_command, buf)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spcom_server {
    pub ch: *mut spcom_channel, // offset=0
}
unsafe impl Sync for spcom_server {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_server>()];
const _: [(); 8] = [(); core::mem::align_of::<spcom_server>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_server, ch)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_user_command {
    pub cmd_id: u32, // offset=0
    pub arg: u32, // offset=4
}
unsafe impl Sync for spcom_user_command {}
const _: [(); 8] = [(); core::mem::size_of::<spcom_user_command>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_user_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(spcom_user_command, cmd_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_user_command, arg)];

// kernel-abi | clang sizeof=37 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_user_create_channel_command {
    _pad_0: [u8; 4],
    pub ch_name: [u8; 32], // offset=4
    pub is_sharable: bool, // offset=36
}
unsafe impl Sync for spcom_user_create_channel_command {}
const _: [(); 37] = [(); core::mem::size_of::<spcom_user_create_channel_command>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_user_create_channel_command>()];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_user_create_channel_command, ch_name)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_user_create_channel_command, is_sharable)];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_user_restart_sp_command {
    _pad_0: [u8; 12],
}
unsafe impl Sync for spcom_user_restart_sp_command {}
const _: [(); 12] = [(); core::mem::size_of::<spcom_user_restart_sp_command>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_user_restart_sp_command>()];

// kernel-abi | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spcom_user_send_modified_command {
    _pad_0: [u8; 4],
    pub ion_info: [spcom_ion_info; 4], // offset=4
    pub timeout_msec: u32, // offset=36
    pub buf_size: u32, // offset=40
    pub buf: [u8; 0], // offset=44
}
unsafe impl Sync for spcom_user_send_modified_command {}
const _: [(); 44] = [(); core::mem::size_of::<spcom_user_send_modified_command>()];
const _: [(); 1] = [(); core::mem::align_of::<spcom_user_send_modified_command>()];
const _: [(); 4] = [(); core::mem::offset_of!(spcom_user_send_modified_command, ion_info)];
const _: [(); 36] = [(); core::mem::offset_of!(spcom_user_send_modified_command, timeout_msec)];
const _: [(); 40] = [(); core::mem::offset_of!(spcom_user_send_modified_command, buf_size)];
const _: [(); 44] = [(); core::mem::offset_of!(spcom_user_send_modified_command, buf)];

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
    _pad_0: [u8; 1348],
    pub tgid: i32, // offset=1348
    _pad_1: [u8; 464],
    pub comm: [u8; 16], // offset=1816
    _pad_2: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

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

