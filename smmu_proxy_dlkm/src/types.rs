// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Object {
    pub invoke: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for Object {}
const _: [(); 16] = [(); core::mem::size_of::<Object>()];
const _: [(); 8] = [(); core::mem::align_of::<Object>()];
const _: [(); 0] = [(); core::mem::offset_of!(Object, invoke)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union ObjectArg {
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for ObjectArg {}
const _: [(); 16] = [(); core::mem::size_of::<ObjectArg>()];
const _: [(); 8] = [(); core::mem::align_of::<ObjectArg>()];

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

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csf_version {
    pub arch_ver: u32, // offset=0
    pub max_ver: u32, // offset=4
    pub min_ver: u32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for csf_version {}
const _: [(); 16] = [(); core::mem::size_of::<csf_version>()];
const _: [(); 4] = [(); core::mem::align_of::<csf_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(csf_version, arch_ver)];
const _: [(); 4] = [(); core::mem::offset_of!(csf_version, max_ver)];
const _: [(); 8] = [(); core::mem::offset_of!(csf_version, min_ver)];
const _: [(); 12] = [(); core::mem::offset_of!(csf_version, padding)];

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

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 80],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_1: [u8; 184],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mem_buf_lend_kernel_arg {
    pub nr_acl_entries: u32, // offset=0
    _pad_0: [u8; 4],
    pub vmids: *mut i32, // offset=8
    pub perms: *mut i32, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for mem_buf_lend_kernel_arg {}
const _: [(); 40] = [(); core::mem::size_of::<mem_buf_lend_kernel_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<mem_buf_lend_kernel_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, nr_acl_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, vmids)];
const _: [(); 16] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, perms)];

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

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 896],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    _pad_0: [u8; 32],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 16],
    pub dma_address: u64, // offset=16
    pub dma_length: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];
const _: [(); 24] = [(); core::mem::offset_of!(scatterlist, dma_length)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    pub nents: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];
const _: [(); 8] = [(); core::mem::offset_of!(sg_table, nents)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_acl_ctl {
    pub dma_buf_fd: u32, // offset=0
    pub padding: u32, // offset=4
}
unsafe impl Sync for smmu_proxy_acl_ctl {}
const _: [(); 8] = [(); core::mem::size_of::<smmu_proxy_acl_ctl>()];
const _: [(); 4] = [(); core::mem::align_of::<smmu_proxy_acl_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_acl_ctl, dma_buf_fd)];
const _: [(); 4] = [(); core::mem::offset_of!(smmu_proxy_acl_ctl, padding)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_get_dma_buf_ctl {
    pub memparcel_hdl: u64, // offset=0
    pub dma_buf_fd: u32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for smmu_proxy_get_dma_buf_ctl {}
const _: [(); 16] = [(); core::mem::size_of::<smmu_proxy_get_dma_buf_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<smmu_proxy_get_dma_buf_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_get_dma_buf_ctl, memparcel_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_get_dma_buf_ctl, dma_buf_fd)];
const _: [(); 12] = [(); core::mem::offset_of!(smmu_proxy_get_dma_buf_ctl, padding)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union smmu_proxy_ioctl_arg {
    pub csf_version: csf_version,
    pub acl_ctl: smmu_proxy_acl_ctl,
    pub wipe_buf_ctl: smmu_proxy_wipe_buf_ctl,
    pub get_dma_buf_ctl: smmu_proxy_get_dma_buf_ctl,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for smmu_proxy_ioctl_arg {}
const _: [(); 16] = [(); core::mem::size_of::<smmu_proxy_ioctl_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<smmu_proxy_ioctl_arg>()];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_map_req {
    pub hdr: smmu_proxy_msg_hdr, // offset=0
    pub hdl: u32, // offset=8
    pub cb_id: u32, // offset=12
    pub acl_desc: gh_acl_desc, // offset=16
}
unsafe impl Sync for smmu_proxy_map_req {}
const _: [(); 20] = [(); core::mem::size_of::<smmu_proxy_map_req>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_map_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_map_req, hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_map_req, hdl)];
const _: [(); 12] = [(); core::mem::offset_of!(smmu_proxy_map_req, cb_id)];
const _: [(); 16] = [(); core::mem::offset_of!(smmu_proxy_map_req, acl_desc)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_map_resp {
    pub hdr: smmu_proxy_resp_hdr, // offset=0
    pub iova: u64, // offset=12
    pub mapping_len: u64, // offset=20
}
unsafe impl Sync for smmu_proxy_map_resp {}
const _: [(); 28] = [(); core::mem::size_of::<smmu_proxy_map_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_map_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_map_resp, hdr)];
const _: [(); 12] = [(); core::mem::offset_of!(smmu_proxy_map_resp, iova)];
const _: [(); 20] = [(); core::mem::offset_of!(smmu_proxy_map_resp, mapping_len)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_msg_hdr {
    pub msg_type: u32, // offset=0
    pub msg_size: u32, // offset=4
}
unsafe impl Sync for smmu_proxy_msg_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<smmu_proxy_msg_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_msg_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_msg_hdr, msg_type)];
const _: [(); 4] = [(); core::mem::offset_of!(smmu_proxy_msg_hdr, msg_size)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_resp_hdr {
    pub msg_type: u32, // offset=0
    pub msg_size: u32, // offset=4
    pub ret: i32, // offset=8
}
unsafe impl Sync for smmu_proxy_resp_hdr {}
const _: [(); 12] = [(); core::mem::size_of::<smmu_proxy_resp_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_resp_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_resp_hdr, msg_type)];
const _: [(); 4] = [(); core::mem::offset_of!(smmu_proxy_resp_hdr, msg_size)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_resp_hdr, ret)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_switch_sid_req {
    pub hdr: smmu_proxy_msg_hdr, // offset=0
    pub cb_id: u32, // offset=8
    pub switch_dir: u32, // offset=12
}
unsafe impl Sync for smmu_proxy_switch_sid_req {}
const _: [(); 16] = [(); core::mem::size_of::<smmu_proxy_switch_sid_req>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_switch_sid_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_switch_sid_req, hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_switch_sid_req, cb_id)];
const _: [(); 12] = [(); core::mem::offset_of!(smmu_proxy_switch_sid_req, switch_dir)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_switch_sid_resp {
    pub hdr: smmu_proxy_resp_hdr, // offset=0
}
unsafe impl Sync for smmu_proxy_switch_sid_resp {}
const _: [(); 12] = [(); core::mem::size_of::<smmu_proxy_switch_sid_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_switch_sid_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_switch_sid_resp, hdr)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_unmap_req {
    pub hdr: smmu_proxy_msg_hdr, // offset=0
    pub hdl: u32, // offset=8
}
unsafe impl Sync for smmu_proxy_unmap_req {}
const _: [(); 12] = [(); core::mem::size_of::<smmu_proxy_unmap_req>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_unmap_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_unmap_req, hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_unmap_req, hdl)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_unmap_resp {
    pub hdr: smmu_proxy_resp_hdr, // offset=0
}
unsafe impl Sync for smmu_proxy_unmap_resp {}
const _: [(); 12] = [(); core::mem::size_of::<smmu_proxy_unmap_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<smmu_proxy_unmap_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_unmap_resp, hdr)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smmu_proxy_wipe_buf_ctl {
    pub context_bank_id_array: u64, // offset=0
    pub num_cb_ids: u32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for smmu_proxy_wipe_buf_ctl {}
const _: [(); 16] = [(); core::mem::size_of::<smmu_proxy_wipe_buf_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<smmu_proxy_wipe_buf_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(smmu_proxy_wipe_buf_ctl, context_bank_id_array)];
const _: [(); 8] = [(); core::mem::offset_of!(smmu_proxy_wipe_buf_ctl, num_cb_ids)];
const _: [(); 12] = [(); core::mem::offset_of!(smmu_proxy_wipe_buf_ctl, padding)];

