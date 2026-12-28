// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dev_pm_qos_req_type
pub const DEV_PM_QOS_RESUME_LATENCY: u32 = 1 as u32;
pub const DEV_PM_QOS_LATENCY_TOLERANCE: u32 = 2 as u32;
pub const DEV_PM_QOS_MIN_FREQUENCY: u32 = 3 as u32;
pub const DEV_PM_QOS_MAX_FREQUENCY: u32 = 4 as u32;
pub const DEV_PM_QOS_FLAGS: u32 = 5 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum fastrpc_driver_status
pub const FASTRPC_PROC_DOWN: u32 = 0 as u32;

// enum fastrpc_response_flags
pub const NORMAL_RESPONSE: u32 = 0 as u32;
pub const EARLY_RESPONSE: u32 = 1 as u32;
pub const USER_EARLY_SIGNAL: u32 = 2 as u32;
pub const COMPLETE_SIGNAL: u32 = 3 as u32;
pub const STATUS_RESPONSE: u32 = 4 as u32;
pub const POLL_MODE: u32 = 5 as u32;

// enum fastrpc_status_flags
pub const FASTRPC_USERPD_UP: u32 = 0 as u32;
pub const FASTRPC_USERPD_EXIT: u32 = 1 as u32;
pub const FASTRPC_USERPD_FORCE_KILL: u32 = 2 as u32;
pub const FASTRPC_USERPD_EXCEPTION: u32 = 3 as u32;
pub const FASTRPC_DSP_SSR: u32 = 4 as u32;

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2c86cf5bd97e {
    pub pgid: i32, // offset=0
    pub namelen: u32, // offset=4
    pub filelen: u32, // offset=8
    pub pageslen: u32, // offset=12
    pub attrs: u32, // offset=16
    pub siglen: u32, // offset=20
}
unsafe impl Sync for __anon_rec_2c86cf5bd97e {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_2c86cf5bd97e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2c86cf5bd97e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, pgid)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, namelen)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, filelen)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, pageslen)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, attrs)];
const _: [(); 20] = [(); core::mem::offset_of!(__anon_rec_2c86cf5bd97e, siglen)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3a9202bc4186 {
    pub pgid: i32, // offset=0
    pub namelen: u32, // offset=4
    pub pageslen: u32, // offset=8
}
unsafe impl Sync for __anon_rec_3a9202bc4186 {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_3a9202bc4186>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_3a9202bc4186>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_3a9202bc4186, pgid)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_3a9202bc4186, namelen)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_3a9202bc4186, pageslen)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_81c312f35e02 {
    pub vm_end: u64,
    pub vm_start: u64,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_81c312f35e02 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_81c312f35e02>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_81c312f35e02>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cpu_topology {
    _pad_0: [u8; 8],
    pub cluster_id: i32, // offset=8
    _pad_1: [u8; 36],
}
unsafe impl Sync for cpu_topology {}
const _: [(); 48] = [(); core::mem::size_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::align_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::offset_of!(cpu_topology, cluster_id)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cred {
    _pad_0: [u8; 12],
    pub gid: kgid_t, // offset=12
    _pad_1: [u8; 144],
    pub group_info: *mut group_info, // offset=160
    _pad_2: [u8; 16],
}
unsafe impl Sync for cred {}
const _: [(); 184] = [(); core::mem::size_of::<cred>()];
const _: [(); 8] = [(); core::mem::align_of::<cred>()];
const _: [(); 12] = [(); core::mem::offset_of!(cred, gid)];
const _: [(); 160] = [(); core::mem::offset_of!(cred, group_info)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_qos_request {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dev_pm_qos_request {}
const _: [(); 72] = [(); core::mem::size_of::<dev_pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_qos_request>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 536],
    pub dma_mask: *mut u64, // offset=608
    _pad_1: [u8; 96],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 608] = [(); core::mem::offset_of!(device, dma_mask)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 24],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_1: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 8],
    pub file: *mut file, // offset=8
    _pad_1: [u8; 96],
    pub r#priv: *mut core::ffi::c_void, // offset=112
    _pad_2: [u8; 112],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf, file)];
const _: [(); 112] = [(); core::mem::offset_of!(dma_buf, r#priv)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 8],
    pub dev: *mut device, // offset=8
    _pad_1: [u8; 40],
    pub r#priv: *mut core::ffi::c_void, // offset=56
    pub dma_map_attrs: u64, // offset=64
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_attachment, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(dma_buf_attachment, r#priv)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_buf_attachment, dma_map_attrs)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_export_info {
    pub exp_name: *const u8, // offset=0
    pub owner: *mut module, // offset=8
    pub ops: *const dma_buf_ops, // offset=16
    pub size: u64, // offset=24
    pub flags: i32, // offset=32
    _pad_0: [u8; 12],
    pub r#priv: *mut core::ffi::c_void, // offset=48
}
unsafe impl Sync for dma_buf_export_info {}
const _: [(); 56] = [(); core::mem::size_of::<dma_buf_export_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_export_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf_export_info, exp_name)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_export_info, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_buf_export_info, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(dma_buf_export_info, size)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_buf_export_info, flags)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_buf_export_info, r#priv)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_ops {
    pub attach: Option<unsafe extern "C" fn(*mut dma_buf, *mut dma_buf_attachment) -> i32>, // offset=0
    pub detach: Option<unsafe extern "C" fn(*mut dma_buf, *mut dma_buf_attachment)>, // offset=8
    _pad_0: [u8; 16],
    pub map_dma_buf: Option<unsafe extern "C" fn(*mut dma_buf_attachment, u32) -> *mut sg_table>, // offset=32
    pub unmap_dma_buf: Option<unsafe extern "C" fn(*mut dma_buf_attachment, *mut sg_table, u32)>, // offset=40
    pub release: Option<unsafe extern "C" fn(*mut dma_buf)>, // offset=48
    _pad_1: [u8; 32],
    pub mmap: Option<unsafe extern "C" fn(*mut dma_buf, *mut vm_area_struct) -> i32>, // offset=88
    pub vmap: Option<unsafe extern "C" fn(*mut dma_buf, *mut iosys_map) -> i32>, // offset=96
    _pad_2: [u8; 16],
}
unsafe impl Sync for dma_buf_ops {}
const _: [(); 120] = [(); core::mem::size_of::<dma_buf_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf_ops, attach)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_ops, detach)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_buf_ops, map_dma_buf)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_buf_ops, unmap_dma_buf)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_buf_ops, release)];
const _: [(); 88] = [(); core::mem::offset_of!(dma_buf_ops, mmap)];
const _: [(); 96] = [(); core::mem::offset_of!(dma_buf_ops, vmap)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dsp_notif_rsp {
    pub ctx: u64, // offset=0
    pub r#type: u32, // offset=8
    pub pid: i32, // offset=12
    pub status: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for dsp_notif_rsp {}
const _: [(); 24] = [(); core::mem::size_of::<dsp_notif_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<dsp_notif_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(dsp_notif_rsp, ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(dsp_notif_rsp, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(dsp_notif_rsp, pid)];
const _: [(); 16] = [(); core::mem::offset_of!(dsp_notif_rsp, status)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_alloc_dma_buf {
    pub fd: i32, // offset=0
    _pad_0: [u8; 4],
    pub size: u64, // offset=8
}
unsafe impl Sync for fastrpc_alloc_dma_buf {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_alloc_dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_alloc_dma_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_alloc_dma_buf, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_alloc_dma_buf, size)];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_buf {
    pub node: list_head, // offset=0
    pub fl: *mut fastrpc_user, // offset=16
    pub dmabuf: *mut dma_buf, // offset=24
    pub dev: *mut device, // offset=32
    pub smmucb: *mut fastrpc_smmu, // offset=40
    pub virt: *mut core::ffi::c_void, // offset=48
    pub r#type: u32, // offset=56
    _pad_0: [u8; 4],
    pub phys: u64, // offset=64
    pub size: u64, // offset=72
    pub lock: mutex, // offset=80
    pub attachments: list_head, // offset=104
    pub raddr: u64, // offset=120
    pub in_use: bool, // offset=128
    _pad_1: [u8; 3],
    pub domain_id: u32, // offset=132
    pub alloc_time: timespec64, // offset=136
    pub scm_assign_time: timespec64, // offset=152
}
unsafe impl Sync for fastrpc_buf {}
const _: [(); 168] = [(); core::mem::size_of::<fastrpc_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_buf, node)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_buf, fl)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_buf, dmabuf)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_buf, dev)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_buf, smmucb)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_buf, virt)];
const _: [(); 56] = [(); core::mem::offset_of!(fastrpc_buf, r#type)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_buf, phys)];
const _: [(); 72] = [(); core::mem::offset_of!(fastrpc_buf, size)];
const _: [(); 80] = [(); core::mem::offset_of!(fastrpc_buf, lock)];
const _: [(); 104] = [(); core::mem::offset_of!(fastrpc_buf, attachments)];
const _: [(); 120] = [(); core::mem::offset_of!(fastrpc_buf, raddr)];
const _: [(); 128] = [(); core::mem::offset_of!(fastrpc_buf, in_use)];
const _: [(); 132] = [(); core::mem::offset_of!(fastrpc_buf, domain_id)];
const _: [(); 136] = [(); core::mem::offset_of!(fastrpc_buf, alloc_time)];
const _: [(); 152] = [(); core::mem::offset_of!(fastrpc_buf, scm_assign_time)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_buf_overlap {
    pub start: u64, // offset=0
    pub end: u64, // offset=8
    pub raix: i32, // offset=16
    _pad_0: [u8; 4],
    pub mstart: u64, // offset=24
    pub mend: u64, // offset=32
    pub offset: u64, // offset=40
}
unsafe impl Sync for fastrpc_buf_overlap {}
const _: [(); 48] = [(); core::mem::size_of::<fastrpc_buf_overlap>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_buf_overlap>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_buf_overlap, start)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_buf_overlap, end)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_buf_overlap, raix)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_buf_overlap, mstart)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_buf_overlap, mend)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_buf_overlap, offset)];

// module-local | clang sizeof=24200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_channel_ctx {
    pub domain_id: i32, // offset=0
    pub sesscount: i32, // offset=4
    pub vmcount: i32, // offset=8
    _pad_0: [u8; 4],
    pub perms: u64, // offset=16
    pub vmperms: [qcom_scm_vmperm; 16], // offset=24
    pub rpdev: *mut rpmsg_device, // offset=152
    pub dev: *mut device, // offset=160
    pub session: [fastrpc_pool_ctx; 14], // offset=168
    pub spd: [fastrpc_static_pd; 4], // offset=11368
    pub lock: spinlock, // offset=11592
    _pad_1: [u8; 4],
    pub ctx_idr: idr, // offset=11600
    pub tgid_frpc_ida: ida, // offset=11624
    pub users: list_head, // offset=11640
    pub refcount: kref, // offset=11656
    pub valid_attributes: bool, // offset=11660
    pub cpuinfo_status: bool, // offset=11661
    pub staticpd_status: bool, // offset=11662
    _pad_2: [u8; 1],
    pub dsp_attributes: [u32; 256], // offset=11664
    pub lowest_capacity_core_count: u32, // offset=12688
    pub qos_latency: u32, // offset=12692
    pub secure_fdevice: *mut fastrpc_device_node, // offset=12696
    pub fdevice: *mut fastrpc_device_node, // offset=12704
    pub gidlist: gid_list, // offset=12712
    pub gmaps: list_head, // offset=12728
    pub gmsg_log: fastrpc_rpmsg_log, // offset=12744
    pub wake_source_secure: *mut wakeup_source, // offset=24024
    pub wake_source: *mut wakeup_source, // offset=24032
    pub wake_mutex: mutex, // offset=24040
    pub secure: bool, // offset=24064
    pub unsigned_support: bool, // offset=24065
    _pad_3: [u8; 6],
    pub dma_mask: u64, // offset=24072
    pub cpuinfo_todsp: u64, // offset=24080
    pub max_sess_per_proc: i32, // offset=24088
    pub pd_type: bool, // offset=24092
    _pad_4: [u8; 3],
    pub teardown: atomic_t, // offset=24096
    _pad_5: [u8; 4],
    pub rootheap_bufs: heap_bufs, // offset=24104
    pub jobid: u64, // offset=24128
    pub smmucb_pool: bool, // offset=24136
    _pad_6: [u8; 3],
    pub invoke_cnt: u32, // offset=24140
    pub ssr_complete: completion, // offset=24144
    pub ssr_wait_queue: wait_queue_head, // offset=24176
}
unsafe impl Sync for fastrpc_channel_ctx {}
const _: [(); 24200] = [(); core::mem::size_of::<fastrpc_channel_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_channel_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_channel_ctx, domain_id)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_channel_ctx, sesscount)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_channel_ctx, vmcount)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_channel_ctx, perms)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_channel_ctx, vmperms)];
const _: [(); 152] = [(); core::mem::offset_of!(fastrpc_channel_ctx, rpdev)];
const _: [(); 160] = [(); core::mem::offset_of!(fastrpc_channel_ctx, dev)];
const _: [(); 168] = [(); core::mem::offset_of!(fastrpc_channel_ctx, session)];
const _: [(); 11368] = [(); core::mem::offset_of!(fastrpc_channel_ctx, spd)];
const _: [(); 11592] = [(); core::mem::offset_of!(fastrpc_channel_ctx, lock)];
const _: [(); 11600] = [(); core::mem::offset_of!(fastrpc_channel_ctx, ctx_idr)];
const _: [(); 11624] = [(); core::mem::offset_of!(fastrpc_channel_ctx, tgid_frpc_ida)];
const _: [(); 11640] = [(); core::mem::offset_of!(fastrpc_channel_ctx, users)];
const _: [(); 11656] = [(); core::mem::offset_of!(fastrpc_channel_ctx, refcount)];
const _: [(); 11660] = [(); core::mem::offset_of!(fastrpc_channel_ctx, valid_attributes)];
const _: [(); 11661] = [(); core::mem::offset_of!(fastrpc_channel_ctx, cpuinfo_status)];
const _: [(); 11662] = [(); core::mem::offset_of!(fastrpc_channel_ctx, staticpd_status)];
const _: [(); 11664] = [(); core::mem::offset_of!(fastrpc_channel_ctx, dsp_attributes)];
const _: [(); 12688] = [(); core::mem::offset_of!(fastrpc_channel_ctx, lowest_capacity_core_count)];
const _: [(); 12692] = [(); core::mem::offset_of!(fastrpc_channel_ctx, qos_latency)];
const _: [(); 12696] = [(); core::mem::offset_of!(fastrpc_channel_ctx, secure_fdevice)];
const _: [(); 12704] = [(); core::mem::offset_of!(fastrpc_channel_ctx, fdevice)];
const _: [(); 12712] = [(); core::mem::offset_of!(fastrpc_channel_ctx, gidlist)];
const _: [(); 12728] = [(); core::mem::offset_of!(fastrpc_channel_ctx, gmaps)];
const _: [(); 12744] = [(); core::mem::offset_of!(fastrpc_channel_ctx, gmsg_log)];
const _: [(); 24024] = [(); core::mem::offset_of!(fastrpc_channel_ctx, wake_source_secure)];
const _: [(); 24032] = [(); core::mem::offset_of!(fastrpc_channel_ctx, wake_source)];
const _: [(); 24040] = [(); core::mem::offset_of!(fastrpc_channel_ctx, wake_mutex)];
const _: [(); 24064] = [(); core::mem::offset_of!(fastrpc_channel_ctx, secure)];
const _: [(); 24065] = [(); core::mem::offset_of!(fastrpc_channel_ctx, unsigned_support)];
const _: [(); 24072] = [(); core::mem::offset_of!(fastrpc_channel_ctx, dma_mask)];
const _: [(); 24080] = [(); core::mem::offset_of!(fastrpc_channel_ctx, cpuinfo_todsp)];
const _: [(); 24088] = [(); core::mem::offset_of!(fastrpc_channel_ctx, max_sess_per_proc)];
const _: [(); 24092] = [(); core::mem::offset_of!(fastrpc_channel_ctx, pd_type)];
const _: [(); 24096] = [(); core::mem::offset_of!(fastrpc_channel_ctx, teardown)];
const _: [(); 24104] = [(); core::mem::offset_of!(fastrpc_channel_ctx, rootheap_bufs)];
const _: [(); 24128] = [(); core::mem::offset_of!(fastrpc_channel_ctx, jobid)];
const _: [(); 24136] = [(); core::mem::offset_of!(fastrpc_channel_ctx, smmucb_pool)];
const _: [(); 24140] = [(); core::mem::offset_of!(fastrpc_channel_ctx, invoke_cnt)];
const _: [(); 24144] = [(); core::mem::offset_of!(fastrpc_channel_ctx, ssr_complete)];
const _: [(); 24176] = [(); core::mem::offset_of!(fastrpc_channel_ctx, ssr_wait_queue)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_common {
    pub glock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub gctx: [*mut fastrpc_channel_ctx; 4], // offset=8
    pub debugfs_root: *mut dentry, // offset=40
    pub debugfs_global_file: *mut dentry, // offset=48
}
unsafe impl Sync for fastrpc_common {}
const _: [(); 56] = [(); core::mem::size_of::<fastrpc_common>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_common>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_common, glock)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_common, gctx)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_common, debugfs_root)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_common, debugfs_global_file)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ctrl_latency {
    pub enable: u32, // offset=0
    pub latency: u32, // offset=4
}
unsafe impl Sync for fastrpc_ctrl_latency {}
const _: [(); 8] = [(); core::mem::size_of::<fastrpc_ctrl_latency>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_ctrl_latency>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ctrl_latency, enable)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_ctrl_latency, latency)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ctrl_pm {
    pub timeout: u32, // offset=0
}
unsafe impl Sync for fastrpc_ctrl_pm {}
const _: [(); 4] = [(); core::mem::size_of::<fastrpc_ctrl_pm>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_ctrl_pm>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ctrl_pm, timeout)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ctrl_smmu {
    pub sharedcb: u32, // offset=0
}
unsafe impl Sync for fastrpc_ctrl_smmu {}
const _: [(); 4] = [(); core::mem::size_of::<fastrpc_ctrl_smmu>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_ctrl_smmu>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ctrl_smmu, sharedcb)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ctrl_wakelock {
    pub enable: u32, // offset=0
}
unsafe impl Sync for fastrpc_ctrl_wakelock {}
const _: [(); 4] = [(); core::mem::size_of::<fastrpc_ctrl_wakelock>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_ctrl_wakelock>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ctrl_wakelock, enable)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_get_hlos_pid {
    pub hlos_pid: i32, // offset=0
}
unsafe impl Sync for fastrpc_dev_get_hlos_pid {}
const _: [(); 4] = [(); core::mem::size_of::<fastrpc_dev_get_hlos_pid>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_dev_get_hlos_pid>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_get_hlos_pid, hlos_pid)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_map_dma {
    pub buf: *mut dma_buf, // offset=0
    pub attrs: u32, // offset=8
    _pad_0: [u8; 4],
    pub size: u64, // offset=16
    pub v_dsp_addr: u64, // offset=24
}
unsafe impl Sync for fastrpc_dev_map_dma {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_dev_map_dma>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dev_map_dma>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, buf)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, attrs)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, size)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, v_dsp_addr)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union fastrpc_dev_param {
    pub map: *mut fastrpc_dev_map_dma,
    pub unmap: *mut fastrpc_dev_unmap_dma,
    pub hpid: *mut fastrpc_dev_get_hlos_pid,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for fastrpc_dev_param {}
const _: [(); 8] = [(); core::mem::size_of::<fastrpc_dev_param>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dev_param>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_unmap_dma {
    pub buf: *mut dma_buf, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for fastrpc_dev_unmap_dma {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_dev_unmap_dma>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dev_unmap_dma>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_unmap_dma, buf)];

// kernel-abi | clang sizeof=864 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_device {
    _pad_0: [u8; 840],
    pub handle: i32, // offset=840
    _pad_1: [u8; 4],
    pub fl: *mut fastrpc_user, // offset=848
    pub dev_close: bool, // offset=856
    _pad_2: [u8; 7],
}
unsafe impl Sync for fastrpc_device {}
const _: [(); 864] = [(); core::mem::size_of::<fastrpc_device>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_device>()];
const _: [(); 840] = [(); core::mem::offset_of!(fastrpc_device, handle)];
const _: [(); 848] = [(); core::mem::offset_of!(fastrpc_device, fl)];
const _: [(); 856] = [(); core::mem::offset_of!(fastrpc_device, dev_close)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_device_node {
    pub cctx: *mut fastrpc_channel_ctx, // offset=0
    pub miscdev: miscdevice, // offset=8
    pub secure: bool, // offset=88
    _pad_0: [u8; 7],
}
unsafe impl Sync for fastrpc_device_node {}
const _: [(); 96] = [(); core::mem::size_of::<fastrpc_device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_device_node, cctx)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_device_node, miscdev)];
const _: [(); 88] = [(); core::mem::offset_of!(fastrpc_device_node, secure)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dma_buf_attachment {
    pub dev: *mut device, // offset=0
    pub sgt: sg_table, // offset=8
    pub node: list_head, // offset=24
}
unsafe impl Sync for fastrpc_dma_buf_attachment {}
const _: [(); 40] = [(); core::mem::size_of::<fastrpc_dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dma_buf_attachment>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dma_buf_attachment, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_dma_buf_attachment, sgt)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_dma_buf_attachment, node)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_driver {
    pub hn: list_head, // offset=0
    _pad_0: [u8; 152],
    pub device: *mut device, // offset=168
    pub handle: i32, // offset=176
    _pad_1: [u8; 4],
    pub probe: Option<unsafe extern "C" fn(*mut fastrpc_device) -> i32>, // offset=184
    pub callback: Option<unsafe extern "C" fn(*mut fastrpc_device, u32) -> i32>, // offset=192
}
unsafe impl Sync for fastrpc_driver {}
const _: [(); 200] = [(); core::mem::size_of::<fastrpc_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_driver, hn)];
const _: [(); 168] = [(); core::mem::offset_of!(fastrpc_driver, device)];
const _: [(); 176] = [(); core::mem::offset_of!(fastrpc_driver, handle)];
const _: [(); 184] = [(); core::mem::offset_of!(fastrpc_driver, probe)];
const _: [(); 192] = [(); core::mem::offset_of!(fastrpc_driver, callback)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dspsignal {
    pub comp: completion, // offset=0
    pub state: i32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for fastrpc_dspsignal {}
const _: [(); 40] = [(); core::mem::size_of::<fastrpc_dspsignal>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dspsignal>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dspsignal, comp)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_dspsignal, state)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_enhanced_invoke {
    pub inv: fastrpc_invoke, // offset=0
    pub crc: u64, // offset=16
    pub perf_kernel: u64, // offset=24
    pub perf_dsp: u64, // offset=32
    _pad_0: [u8; 80],
}
unsafe impl Sync for fastrpc_enhanced_invoke {}
const _: [(); 120] = [(); core::mem::size_of::<fastrpc_enhanced_invoke>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_enhanced_invoke>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_enhanced_invoke, inv)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_enhanced_invoke, crc)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_enhanced_invoke, perf_kernel)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_enhanced_invoke, perf_dsp)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_init_create {
    pub filelen: u32, // offset=0
    pub filefd: i32, // offset=4
    pub attrs: u32, // offset=8
    pub siglen: u32, // offset=12
    pub file: u64, // offset=16
}
unsafe impl Sync for fastrpc_init_create {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_init_create>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_init_create>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_init_create, filelen)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_init_create, filefd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_init_create, attrs)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_init_create, siglen)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_init_create, file)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_init_create_static {
    pub namelen: u32, // offset=0
    pub memlen: u32, // offset=4
    pub name: u64, // offset=8
}
unsafe impl Sync for fastrpc_init_create_static {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_init_create_static>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_init_create_static>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_init_create_static, namelen)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_init_create_static, memlen)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_init_create_static, name)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_internal_config {
    pub user_fd: i32, // offset=0
    pub user_size: i32, // offset=4
    pub root_addr: u64, // offset=8
    pub root_size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for fastrpc_internal_config {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_internal_config>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_internal_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_internal_config, user_fd)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_internal_config, user_size)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_internal_config, root_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_internal_config, root_size)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_internal_control {
    pub req: u32, // offset=0
    pub lp: fastrpc_ctrl_latency, // offset=4
}
unsafe impl Sync for fastrpc_internal_control {}
impl fastrpc_internal_control {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_pm(this: *mut Self) -> *mut fastrpc_ctrl_pm {
        (this as *mut u8).add(4) as *mut fastrpc_ctrl_pm
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_pm(this: *const Self) -> fastrpc_ctrl_pm {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const fastrpc_ctrl_pm)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_pm(this: *mut Self, __val: fastrpc_ctrl_pm) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut fastrpc_ctrl_pm, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_smmu(this: *mut Self) -> *mut fastrpc_ctrl_smmu {
        (this as *mut u8).add(4) as *mut fastrpc_ctrl_smmu
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_smmu(this: *const Self) -> fastrpc_ctrl_smmu {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const fastrpc_ctrl_smmu)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_smmu(this: *mut Self, __val: fastrpc_ctrl_smmu) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut fastrpc_ctrl_smmu, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_wp(this: *mut Self) -> *mut fastrpc_ctrl_wakelock {
        (this as *mut u8).add(4) as *mut fastrpc_ctrl_wakelock
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_wp(this: *const Self) -> fastrpc_ctrl_wakelock {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const fastrpc_ctrl_wakelock)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_wp(this: *mut Self, __val: fastrpc_ctrl_wakelock) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut fastrpc_ctrl_wakelock, __val);
    }
}
const _: [(); 12] = [(); core::mem::size_of::<fastrpc_internal_control>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_internal_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_internal_control, req)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_internal_control, lp)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_internal_dspsignal {
    pub req: u32, // offset=0
    pub signal_id: u32, // offset=4
    pub timeout_usec: u32, // offset=8
}
unsafe impl Sync for fastrpc_internal_dspsignal {}
const _: [(); 12] = [(); core::mem::size_of::<fastrpc_internal_dspsignal>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_internal_dspsignal>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_internal_dspsignal, req)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_internal_dspsignal, signal_id)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_internal_dspsignal, timeout_usec)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_internal_notif_rsp {
    pub domain: u32, // offset=0
    pub session: u32, // offset=4
    pub status: u32, // offset=8
}
unsafe impl Sync for fastrpc_internal_notif_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<fastrpc_internal_notif_rsp>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_internal_notif_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_internal_notif_rsp, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_internal_notif_rsp, session)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_internal_notif_rsp, status)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_internal_sessinfo {
    pub domain_id: u32, // offset=0
    pub session_id: u32, // offset=4
    pub pd: u32, // offset=8
    pub sharedcb: u32, // offset=12
}
unsafe impl Sync for fastrpc_internal_sessinfo {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_internal_sessinfo>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_internal_sessinfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_internal_sessinfo, domain_id)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_internal_sessinfo, session_id)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_internal_sessinfo, pd)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_internal_sessinfo, sharedcb)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke {
    pub handle: u32, // offset=0
    pub sc: u32, // offset=4
    pub args: u64, // offset=8
}
unsafe impl Sync for fastrpc_invoke {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_invoke>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_invoke>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke, handle)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_invoke, sc)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_invoke, args)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke_args {
    pub ptr: u64, // offset=0
    pub length: u64, // offset=8
    pub fd: i32, // offset=16
    pub attr: u32, // offset=20
}
unsafe impl Sync for fastrpc_invoke_args {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_invoke_args>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_invoke_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke_args, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_invoke_args, length)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_invoke_args, fd)];
const _: [(); 20] = [(); core::mem::offset_of!(fastrpc_invoke_args, attr)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke_buf {
    pub num: u32, // offset=0
    pub pgidx: u32, // offset=4
}
unsafe impl Sync for fastrpc_invoke_buf {}
const _: [(); 8] = [(); core::mem::size_of::<fastrpc_invoke_buf>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_invoke_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke_buf, num)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_invoke_buf, pgidx)];

// module-local | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke_ctx {
    pub node: list_head, // offset=0
    pub nscalars: i32, // offset=16
    pub nbufs: i32, // offset=20
    pub retval: i32, // offset=24
    pub pid: i32, // offset=28
    pub tgid: i32, // offset=32
    pub sc: u32, // offset=36
    pub handle: u32, // offset=40
    _pad_0: [u8; 4],
    pub crc: *mut u32, // offset=48
    pub early_wake_time: u32, // offset=56
    _pad_1: [u8; 4],
    pub perf_kernel: *mut u64, // offset=64
    pub perf_dsp: *mut u64, // offset=72
    pub ctxid: u64, // offset=80
    pub msg_sz: u64, // offset=88
    pub is_work_done: bool, // offset=96
    _pad_2: [u8; 3],
    pub rsp_flags: u32, // offset=100
    pub refcount: kref, // offset=104
    _pad_3: [u8; 4],
    pub work: completion, // offset=112
    pub msg: fastrpc_msg, // offset=144
    pub fl: *mut fastrpc_user, // offset=184
    pub rpra: *mut fastrpc_remote_arg, // offset=192
    pub outbufs: *mut fastrpc_remote_arg, // offset=200
    pub maps: *mut *mut fastrpc_map, // offset=208
    pub buf: *mut fastrpc_buf, // offset=216
    pub args: *mut fastrpc_invoke_args, // offset=224
    pub olaps: *mut fastrpc_buf_overlap, // offset=232
    pub cctx: *mut fastrpc_channel_ctx, // offset=240
    pub perf: *mut fastrpc_perf, // offset=248
}
unsafe impl Sync for fastrpc_invoke_ctx {}
const _: [(); 256] = [(); core::mem::size_of::<fastrpc_invoke_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_invoke_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, node)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, nscalars)];
const _: [(); 20] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, nbufs)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, retval)];
const _: [(); 28] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, pid)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, tgid)];
const _: [(); 36] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, sc)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, handle)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, crc)];
const _: [(); 56] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, early_wake_time)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, perf_kernel)];
const _: [(); 72] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, perf_dsp)];
const _: [(); 80] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, ctxid)];
const _: [(); 88] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, msg_sz)];
const _: [(); 96] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, is_work_done)];
const _: [(); 100] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, rsp_flags)];
const _: [(); 104] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, refcount)];
const _: [(); 112] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, work)];
const _: [(); 144] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, msg)];
const _: [(); 184] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, fl)];
const _: [(); 192] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, rpra)];
const _: [(); 200] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, outbufs)];
const _: [(); 208] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, maps)];
const _: [(); 216] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, buf)];
const _: [(); 224] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, args)];
const _: [(); 232] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, olaps)];
const _: [(); 240] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, cctx)];
const _: [(); 248] = [(); core::mem::offset_of!(fastrpc_invoke_ctx, perf)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke_rsp {
    pub ctx: u64, // offset=0
    pub retval: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for fastrpc_invoke_rsp {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_invoke_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_invoke_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke_rsp, ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_invoke_rsp, retval)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_invoke_rspv2 {
    pub ctx: u64, // offset=0
    pub retval: i32, // offset=8
    pub flags: u32, // offset=12
    pub early_wake_time: u32, // offset=16
    pub version: u32, // offset=20
}
unsafe impl Sync for fastrpc_invoke_rspv2 {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_invoke_rspv2>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_invoke_rspv2>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_invoke_rspv2, ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_invoke_rspv2, retval)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_invoke_rspv2, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_invoke_rspv2, early_wake_time)];
const _: [(); 20] = [(); core::mem::offset_of!(fastrpc_invoke_rspv2, version)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ioctl_capability {
    pub domain: u32, // offset=0
    pub attribute_id: u32, // offset=4
    pub capability: u32, // offset=8
    _pad_0: [u8; 16],
}
unsafe impl Sync for fastrpc_ioctl_capability {}
const _: [(); 28] = [(); core::mem::size_of::<fastrpc_ioctl_capability>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_ioctl_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ioctl_capability, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_ioctl_capability, attribute_id)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_ioctl_capability, capability)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_ioctl_multimode_invoke {
    pub req: u32, // offset=0
    _pad_0: [u8; 4],
    pub invparam: u64, // offset=8
    pub size: u64, // offset=16
    _pad_1: [u8; 32],
}
unsafe impl Sync for fastrpc_ioctl_multimode_invoke {}
const _: [(); 56] = [(); core::mem::size_of::<fastrpc_ioctl_multimode_invoke>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_ioctl_multimode_invoke>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_ioctl_multimode_invoke, req)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_ioctl_multimode_invoke, invparam)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_ioctl_multimode_invoke, size)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_map {
    pub node: list_head, // offset=0
    pub fl: *mut fastrpc_user, // offset=16
    pub fd: i32, // offset=24
    _pad_0: [u8; 4],
    pub buf: *mut dma_buf, // offset=32
    pub table: *mut sg_table, // offset=40
    pub attach: *mut dma_buf_attachment, // offset=48
    pub smmucb: *mut fastrpc_smmu, // offset=56
    pub phys: u64, // offset=64
    pub size: u64, // offset=72
    pub va: *mut core::ffi::c_void, // offset=80
    pub len: u64, // offset=88
    pub raddr: u64, // offset=96
    pub attr: u32, // offset=104
    pub flags: u32, // offset=108
    pub refcount: kref, // offset=112
    pub secure: i32, // offset=116
    pub state: atomic_t, // offset=120
    _pad_1: [u8; 4],
}
unsafe impl Sync for fastrpc_map {}
const _: [(); 128] = [(); core::mem::size_of::<fastrpc_map>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_map, node)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_map, fl)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_map, fd)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_map, buf)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_map, table)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_map, attach)];
const _: [(); 56] = [(); core::mem::offset_of!(fastrpc_map, smmucb)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_map, phys)];
const _: [(); 72] = [(); core::mem::offset_of!(fastrpc_map, size)];
const _: [(); 80] = [(); core::mem::offset_of!(fastrpc_map, va)];
const _: [(); 88] = [(); core::mem::offset_of!(fastrpc_map, len)];
const _: [(); 96] = [(); core::mem::offset_of!(fastrpc_map, raddr)];
const _: [(); 104] = [(); core::mem::offset_of!(fastrpc_map, attr)];
const _: [(); 108] = [(); core::mem::offset_of!(fastrpc_map, flags)];
const _: [(); 112] = [(); core::mem::offset_of!(fastrpc_map, refcount)];
const _: [(); 116] = [(); core::mem::offset_of!(fastrpc_map, secure)];
const _: [(); 120] = [(); core::mem::offset_of!(fastrpc_map, state)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mem_map {
    pub version: i32, // offset=0
    pub fd: i32, // offset=4
    pub offset: i32, // offset=8
    pub flags: u32, // offset=12
    pub vaddrin: u64, // offset=16
    pub length: u64, // offset=24
    pub vaddrout: u64, // offset=32
    pub attrs: i32, // offset=40
    _pad_0: [u8; 20],
}
unsafe impl Sync for fastrpc_mem_map {}
const _: [(); 64] = [(); core::mem::size_of::<fastrpc_mem_map>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mem_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_mem_map, version)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_mem_map, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_mem_map, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_mem_map, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_mem_map, vaddrin)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_mem_map, length)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_mem_map, vaddrout)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_mem_map, attrs)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mem_map_req_msg {
    pub pgid: i32, // offset=0
    pub fd: i32, // offset=4
    pub offset: i32, // offset=8
    pub flags: u32, // offset=12
    pub vaddrin: u64, // offset=16
    pub num: i32, // offset=24
    pub data_len: i32, // offset=28
}
unsafe impl Sync for fastrpc_mem_map_req_msg {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_mem_map_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mem_map_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, pgid)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, vaddrin)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, num)];
const _: [(); 28] = [(); core::mem::offset_of!(fastrpc_mem_map_req_msg, data_len)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mem_unmap {
    _pad_0: [u8; 4],
    pub fd: i32, // offset=4
    pub vaddr: u64, // offset=8
    _pad_1: [u8; 32],
}
unsafe impl Sync for fastrpc_mem_unmap {}
const _: [(); 48] = [(); core::mem::size_of::<fastrpc_mem_unmap>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mem_unmap>()];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_mem_unmap, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_mem_unmap, vaddr)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mem_unmap_req_msg {
    pub pgid: i32, // offset=0
    pub fd: i32, // offset=4
    pub vaddrin: u64, // offset=8
    pub len: u64, // offset=16
}
unsafe impl Sync for fastrpc_mem_unmap_req_msg {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_mem_unmap_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mem_unmap_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_mem_unmap_req_msg, pgid)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_mem_unmap_req_msg, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_mem_unmap_req_msg, vaddrin)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_mem_unmap_req_msg, len)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mmap_req_msg {
    pub pgid: i32, // offset=0
    pub flags: u32, // offset=4
    pub vaddr: u64, // offset=8
    pub num: i32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for fastrpc_mmap_req_msg {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_mmap_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mmap_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_mmap_req_msg, pgid)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_mmap_req_msg, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_mmap_req_msg, vaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_mmap_req_msg, num)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_mmap_rsp_msg {
    pub vaddr: u64, // offset=0
}
unsafe impl Sync for fastrpc_mmap_rsp_msg {}
const _: [(); 8] = [(); core::mem::size_of::<fastrpc_mmap_rsp_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_mmap_rsp_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_mmap_rsp_msg, vaddr)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_msg {
    pub pid: i32, // offset=0
    pub tid: i32, // offset=4
    pub ctx: u64, // offset=8
    pub handle: u32, // offset=16
    pub sc: u32, // offset=20
    pub addr: u64, // offset=24
    pub size: u64, // offset=32
}
unsafe impl Sync for fastrpc_msg {}
const _: [(); 40] = [(); core::mem::size_of::<fastrpc_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_msg, pid)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_msg, tid)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_msg, ctx)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_msg, handle)];
const _: [(); 20] = [(); core::mem::offset_of!(fastrpc_msg, sc)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_msg, addr)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_msg, size)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_munmap_req_msg {
    pub pgid: i32, // offset=0
    _pad_0: [u8; 4],
    pub vaddr: u64, // offset=8
    pub size: u64, // offset=16
}
unsafe impl Sync for fastrpc_munmap_req_msg {}
const _: [(); 24] = [(); core::mem::size_of::<fastrpc_munmap_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_munmap_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_munmap_req_msg, pgid)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_munmap_req_msg, vaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_munmap_req_msg, size)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_notif_queue {
    pub notif_queue_count: atomic_t, // offset=0
    _pad_0: [u8; 4],
    pub notif_wait_queue: wait_queue_head, // offset=8
    pub nqlock: spinlock, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for fastrpc_notif_queue {}
const _: [(); 40] = [(); core::mem::size_of::<fastrpc_notif_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_notif_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_notif_queue, notif_queue_count)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_notif_queue, notif_wait_queue)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_notif_queue, nqlock)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_notif_rsp {
    pub notifn: list_head, // offset=0
    pub domain: u32, // offset=16
    pub session: u32, // offset=20
    pub status: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for fastrpc_notif_rsp {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_notif_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_notif_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_notif_rsp, notifn)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_notif_rsp, domain)];
const _: [(); 20] = [(); core::mem::offset_of!(fastrpc_notif_rsp, session)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_notif_rsp, status)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_perf {
    pub count: u64, // offset=0
    pub flush: u64, // offset=8
    pub map: u64, // offset=16
    pub copy: u64, // offset=24
    pub link: u64, // offset=32
    pub getargs: u64, // offset=40
    pub putargs: u64, // offset=48
    pub invargs: u64, // offset=56
    pub invoke: u64, // offset=64
    pub tid: u64, // offset=72
}
unsafe impl Sync for fastrpc_perf {}
const _: [(); 80] = [(); core::mem::size_of::<fastrpc_perf>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_perf>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_perf, count)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_perf, flush)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_perf, map)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_perf, copy)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_perf, link)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_perf, getargs)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_perf, putargs)];
const _: [(); 56] = [(); core::mem::offset_of!(fastrpc_perf, invargs)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_perf, invoke)];
const _: [(); 72] = [(); core::mem::offset_of!(fastrpc_perf, tid)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_phy_page {
    pub addr: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for fastrpc_phy_page {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_phy_page>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_phy_page>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_phy_page, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_phy_page, size)];

// module-local | clang sizeof=800 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_pool_ctx {
    pub smmucb: [fastrpc_smmu; 7], // offset=0
    pub pd_type: u32, // offset=784
    pub secure: bool, // offset=788
    pub sharedcb: bool, // offset=789
    _pad_0: [u8; 2],
    pub smmucount: u32, // offset=792
    pub usecount: i32, // offset=796
}
unsafe impl Sync for fastrpc_pool_ctx {}
const _: [(); 800] = [(); core::mem::size_of::<fastrpc_pool_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_pool_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_pool_ctx, smmucb)];
const _: [(); 784] = [(); core::mem::offset_of!(fastrpc_pool_ctx, pd_type)];
const _: [(); 788] = [(); core::mem::offset_of!(fastrpc_pool_ctx, secure)];
const _: [(); 789] = [(); core::mem::offset_of!(fastrpc_pool_ctx, sharedcb)];
const _: [(); 792] = [(); core::mem::offset_of!(fastrpc_pool_ctx, smmucount)];
const _: [(); 796] = [(); core::mem::offset_of!(fastrpc_pool_ctx, usecount)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union fastrpc_remote_arg {
    pub buf: fastrpc_remote_buf,
    pub dma: fastrpc_remote_dmahandle,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for fastrpc_remote_arg {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_remote_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_remote_arg>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_remote_buf {
    pub pv: u64, // offset=0
    pub len: u64, // offset=8
}
unsafe impl Sync for fastrpc_remote_buf {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_remote_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_remote_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_remote_buf, pv)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_remote_buf, len)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_remote_dmahandle {
    pub fd: i32, // offset=0
    pub offset: u32, // offset=4
    pub len: u32, // offset=8
}
unsafe impl Sync for fastrpc_remote_dmahandle {}
const _: [(); 12] = [(); core::mem::size_of::<fastrpc_remote_dmahandle>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_remote_dmahandle>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_remote_dmahandle, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_remote_dmahandle, offset)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_remote_dmahandle, len)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_req_mmap {
    pub fd: i32, // offset=0
    pub flags: u32, // offset=4
    pub vaddrin: u64, // offset=8
    pub size: u64, // offset=16
    pub vaddrout: u64, // offset=24
}
unsafe impl Sync for fastrpc_req_mmap {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_req_mmap>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_req_mmap>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_req_mmap, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_req_mmap, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_req_mmap, vaddrin)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_req_mmap, size)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_req_mmap, vaddrout)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_req_munmap {
    pub vaddrout: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for fastrpc_req_munmap {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_req_munmap>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_req_munmap>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_req_munmap, vaddrout)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_req_munmap, size)];

// module-local | clang sizeof=11280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_rpmsg_log {
    pub tx_index: u32, // offset=0
    pub rx_index: u32, // offset=4
    pub tx_msgs: [fastrpc_tx_msg; 128], // offset=8
    pub rx_msgs: [fastrpc_rx_msg; 128], // offset=7176
    pub tx_lock: spinlock, // offset=11272
    pub rx_lock: spinlock, // offset=11276
}
unsafe impl Sync for fastrpc_rpmsg_log {}
const _: [(); 11280] = [(); core::mem::size_of::<fastrpc_rpmsg_log>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_rpmsg_log>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, tx_index)];
const _: [(); 4] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, rx_index)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, tx_msgs)];
const _: [(); 7176] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, rx_msgs)];
const _: [(); 11272] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, tx_lock)];
const _: [(); 11276] = [(); core::mem::offset_of!(fastrpc_rpmsg_log, rx_lock)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_rx_msg {
    pub rsp: fastrpc_invoke_rspv2, // offset=0
    pub ns: i64, // offset=24
}
unsafe impl Sync for fastrpc_rx_msg {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_rx_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_rx_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_rx_msg, rsp)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_rx_msg, ns)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_smmu {
    pub dev: *mut device, // offset=0
    pub sid: i32, // offset=8
    pub valid: bool, // offset=12
    _pad_0: [u8; 3],
    pub map_mutex: mutex, // offset=16
    pub frpc_genpool: *mut gen_pool, // offset=40
    pub frpc_genpool_buf: *mut fastrpc_buf, // offset=48
    pub genpool_iova: u64, // offset=56
    pub genpool_size: u64, // offset=64
    pub allocatedbytes: u64, // offset=72
    pub totalbytes: u64, // offset=80
    pub minallocsize: u64, // offset=88
    pub maxallocsize: u64, // offset=96
    pub sess: *mut fastrpc_pool_ctx, // offset=104
}
unsafe impl Sync for fastrpc_smmu {}
const _: [(); 112] = [(); core::mem::size_of::<fastrpc_smmu>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_smmu>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_smmu, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_smmu, sid)];
const _: [(); 12] = [(); core::mem::offset_of!(fastrpc_smmu, valid)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_smmu, map_mutex)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_smmu, frpc_genpool)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_smmu, frpc_genpool_buf)];
const _: [(); 56] = [(); core::mem::offset_of!(fastrpc_smmu, genpool_iova)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_smmu, genpool_size)];
const _: [(); 72] = [(); core::mem::offset_of!(fastrpc_smmu, allocatedbytes)];
const _: [(); 80] = [(); core::mem::offset_of!(fastrpc_smmu, totalbytes)];
const _: [(); 88] = [(); core::mem::offset_of!(fastrpc_smmu, minallocsize)];
const _: [(); 96] = [(); core::mem::offset_of!(fastrpc_smmu, maxallocsize)];
const _: [(); 104] = [(); core::mem::offset_of!(fastrpc_smmu, sess)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_static_pd {
    pub servloc_name: *mut u8, // offset=0
    pub spdname: *mut u8, // offset=8
    pub pdrhandle: *mut core::ffi::c_void, // offset=16
    pub pdrcount: u64, // offset=24
    pub prevpdrcount: u64, // offset=32
    pub ispdup: atomic_t, // offset=40
    pub is_attached: atomic_t, // offset=44
    pub cctx: *mut fastrpc_channel_ctx, // offset=48
}
unsafe impl Sync for fastrpc_static_pd {}
const _: [(); 56] = [(); core::mem::size_of::<fastrpc_static_pd>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_static_pd>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_static_pd, servloc_name)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_static_pd, spdname)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_static_pd, pdrhandle)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_static_pd, pdrcount)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_static_pd, prevpdrcount)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_static_pd, ispdup)];
const _: [(); 44] = [(); core::mem::offset_of!(fastrpc_static_pd, is_attached)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_static_pd, cctx)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_tx_msg {
    pub msg: fastrpc_msg, // offset=0
    pub rpmsg_send_err: i32, // offset=40
    _pad_0: [u8; 4],
    pub ns: i64, // offset=48
}
unsafe impl Sync for fastrpc_tx_msg {}
const _: [(); 56] = [(); core::mem::size_of::<fastrpc_tx_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_tx_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_tx_msg, msg)];
const _: [(); 40] = [(); core::mem::offset_of!(fastrpc_tx_msg, rpmsg_send_err)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_tx_msg, ns)];

// module-local | clang sizeof=576 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_user {
    pub user: list_head, // offset=0
    pub maps: list_head, // offset=16
    pub pending: list_head, // offset=32
    pub interrupted: list_head, // offset=48
    pub mmaps: list_head, // offset=64
    pub cached_bufs: list_head, // offset=80
    pub fastrpc_drivers: list_head, // offset=96
    pub cctx: *mut fastrpc_channel_ctx, // offset=112
    pub sctx: *mut fastrpc_pool_ctx, // offset=120
    pub secsctx: *mut fastrpc_pool_ctx, // offset=128
    pub init_mem: *mut fastrpc_buf, // offset=136
    pub pers_hdr_buf: *mut fastrpc_buf, // offset=144
    pub proc_init_sharedbuf: *mut fastrpc_buf, // offset=152
    pub spd: *mut fastrpc_static_pd, // offset=160
    pub hdr_bufs: *mut fastrpc_buf, // offset=168
    pub device: *mut fastrpc_device, // offset=176
    pub debugfs_file_create: atomic_t, // offset=184
    _pad_0: [u8; 4],
    pub debugfs_file: *mut dentry, // offset=192
    pub debugfs_buf: *mut u8, // offset=200
    pub tgid: i32, // offset=208
    pub tgid_frpc: i32, // offset=212
    pub pd_type: u32, // offset=216
    pub num_cached_buf: u32, // offset=220
    pub num_pers_hdrs: u32, // offset=224
    pub profile: u32, // offset=228
    pub sessionid: i32, // offset=232
    pub poll_timeout: u32, // offset=236
    pub ws_timeout: u32, // offset=240
    pub qos_request: u32, // offset=244
    pub wake_enable: u32, // offset=248
    pub is_secure_dev: bool, // offset=252
    pub poll_mode: bool, // offset=253
    pub is_unsigned_pd: bool, // offset=254
    pub is_dma_invoke_pend: bool, // offset=255
    pub sharedcb: bool, // offset=256
    _pad_1: [u8; 7],
    pub servloc_name: *mut u8, // offset=264
    pub lock: spinlock, // offset=272
    pub dspsignals_lock: spinlock, // offset=276
    pub remote_map_mutex: mutex, // offset=280
    pub map_mutex: mutex, // offset=304
    pub signal_create_mutex: mutex, // offset=328
    pub pm_qos_mutex: mutex, // offset=352
    pub dma_invoke: completion, // offset=376
    pub signal_groups: [*mut fastrpc_dspsignal; 4], // offset=408
    pub dev_pm_qos_req: *mut dev_pm_qos_request, // offset=440
    pub proc_state_notif: fastrpc_notif_queue, // offset=448
    pub notif_queue: list_head, // offset=488
    pub config: fastrpc_internal_config, // offset=504
    pub multi_session_support: bool, // offset=528
    pub untrusted_process: bool, // offset=529
    pub set_session_info: bool, // offset=530
    _pad_2: [u8; 1],
    pub state: atomic_t, // offset=532
    pub exit_notif: bool, // offset=536
    _pad_3: [u8; 3],
    pub refcount: kref, // offset=540
    pub put_work: work_struct, // offset=544
}
unsafe impl Sync for fastrpc_user {}
const _: [(); 576] = [(); core::mem::size_of::<fastrpc_user>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_user>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_user, user)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_user, maps)];
const _: [(); 32] = [(); core::mem::offset_of!(fastrpc_user, pending)];
const _: [(); 48] = [(); core::mem::offset_of!(fastrpc_user, interrupted)];
const _: [(); 64] = [(); core::mem::offset_of!(fastrpc_user, mmaps)];
const _: [(); 80] = [(); core::mem::offset_of!(fastrpc_user, cached_bufs)];
const _: [(); 96] = [(); core::mem::offset_of!(fastrpc_user, fastrpc_drivers)];
const _: [(); 112] = [(); core::mem::offset_of!(fastrpc_user, cctx)];
const _: [(); 120] = [(); core::mem::offset_of!(fastrpc_user, sctx)];
const _: [(); 128] = [(); core::mem::offset_of!(fastrpc_user, secsctx)];
const _: [(); 136] = [(); core::mem::offset_of!(fastrpc_user, init_mem)];
const _: [(); 144] = [(); core::mem::offset_of!(fastrpc_user, pers_hdr_buf)];
const _: [(); 152] = [(); core::mem::offset_of!(fastrpc_user, proc_init_sharedbuf)];
const _: [(); 160] = [(); core::mem::offset_of!(fastrpc_user, spd)];
const _: [(); 168] = [(); core::mem::offset_of!(fastrpc_user, hdr_bufs)];
const _: [(); 176] = [(); core::mem::offset_of!(fastrpc_user, device)];
const _: [(); 184] = [(); core::mem::offset_of!(fastrpc_user, debugfs_file_create)];
const _: [(); 192] = [(); core::mem::offset_of!(fastrpc_user, debugfs_file)];
const _: [(); 200] = [(); core::mem::offset_of!(fastrpc_user, debugfs_buf)];
const _: [(); 208] = [(); core::mem::offset_of!(fastrpc_user, tgid)];
const _: [(); 212] = [(); core::mem::offset_of!(fastrpc_user, tgid_frpc)];
const _: [(); 216] = [(); core::mem::offset_of!(fastrpc_user, pd_type)];
const _: [(); 220] = [(); core::mem::offset_of!(fastrpc_user, num_cached_buf)];
const _: [(); 224] = [(); core::mem::offset_of!(fastrpc_user, num_pers_hdrs)];
const _: [(); 228] = [(); core::mem::offset_of!(fastrpc_user, profile)];
const _: [(); 232] = [(); core::mem::offset_of!(fastrpc_user, sessionid)];
const _: [(); 236] = [(); core::mem::offset_of!(fastrpc_user, poll_timeout)];
const _: [(); 240] = [(); core::mem::offset_of!(fastrpc_user, ws_timeout)];
const _: [(); 244] = [(); core::mem::offset_of!(fastrpc_user, qos_request)];
const _: [(); 248] = [(); core::mem::offset_of!(fastrpc_user, wake_enable)];
const _: [(); 252] = [(); core::mem::offset_of!(fastrpc_user, is_secure_dev)];
const _: [(); 253] = [(); core::mem::offset_of!(fastrpc_user, poll_mode)];
const _: [(); 254] = [(); core::mem::offset_of!(fastrpc_user, is_unsigned_pd)];
const _: [(); 255] = [(); core::mem::offset_of!(fastrpc_user, is_dma_invoke_pend)];
const _: [(); 256] = [(); core::mem::offset_of!(fastrpc_user, sharedcb)];
const _: [(); 264] = [(); core::mem::offset_of!(fastrpc_user, servloc_name)];
const _: [(); 272] = [(); core::mem::offset_of!(fastrpc_user, lock)];
const _: [(); 276] = [(); core::mem::offset_of!(fastrpc_user, dspsignals_lock)];
const _: [(); 280] = [(); core::mem::offset_of!(fastrpc_user, remote_map_mutex)];
const _: [(); 304] = [(); core::mem::offset_of!(fastrpc_user, map_mutex)];
const _: [(); 328] = [(); core::mem::offset_of!(fastrpc_user, signal_create_mutex)];
const _: [(); 352] = [(); core::mem::offset_of!(fastrpc_user, pm_qos_mutex)];
const _: [(); 376] = [(); core::mem::offset_of!(fastrpc_user, dma_invoke)];
const _: [(); 408] = [(); core::mem::offset_of!(fastrpc_user, signal_groups)];
const _: [(); 440] = [(); core::mem::offset_of!(fastrpc_user, dev_pm_qos_req)];
const _: [(); 448] = [(); core::mem::offset_of!(fastrpc_user, proc_state_notif)];
const _: [(); 488] = [(); core::mem::offset_of!(fastrpc_user, notif_queue)];
const _: [(); 504] = [(); core::mem::offset_of!(fastrpc_user, config)];
const _: [(); 528] = [(); core::mem::offset_of!(fastrpc_user, multi_session_support)];
const _: [(); 529] = [(); core::mem::offset_of!(fastrpc_user, untrusted_process)];
const _: [(); 530] = [(); core::mem::offset_of!(fastrpc_user, set_session_info)];
const _: [(); 532] = [(); core::mem::offset_of!(fastrpc_user, state)];
const _: [(); 536] = [(); core::mem::offset_of!(fastrpc_user, exit_notif)];
const _: [(); 540] = [(); core::mem::offset_of!(fastrpc_user, refcount)];
const _: [(); 544] = [(); core::mem::offset_of!(fastrpc_user, put_work)];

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
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    _pad_1: [u8; 48],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_2: [u8; 8],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_4: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(file_operations, llseek)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gen_pool {
    _pad_0: [u8; 56],
}
unsafe impl Sync for gen_pool {}
const _: [(); 56] = [(); core::mem::size_of::<gen_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<gen_pool>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gid_list {
    pub gids: *mut u32, // offset=0
    pub gidcount: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for gid_list {}
const _: [(); 16] = [(); core::mem::size_of::<gid_list>()];
const _: [(); 8] = [(); core::mem::align_of::<gid_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(gid_list, gids)];
const _: [(); 8] = [(); core::mem::offset_of!(gid_list, gidcount)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct group_info {
    _pad_0: [u8; 4],
    pub ngroups: i32, // offset=4
    pub gid: [kgid_t; 0], // offset=8
}
unsafe impl Sync for group_info {}
const _: [(); 8] = [(); core::mem::size_of::<group_info>()];
const _: [(); 4] = [(); core::mem::align_of::<group_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(group_info, ngroups)];
const _: [(); 8] = [(); core::mem::offset_of!(group_info, gid)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct heap_bufs {
    pub list: list_head, // offset=0
    pub num: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for heap_bufs {}
const _: [(); 24] = [(); core::mem::size_of::<heap_bufs>()];
const _: [(); 8] = [(); core::mem::align_of::<heap_bufs>()];
const _: [(); 0] = [(); core::mem::offset_of!(heap_bufs, list)];
const _: [(); 16] = [(); core::mem::offset_of!(heap_bufs, num)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ida {
    _pad_0: [u8; 16],
}
unsafe impl Sync for ida {}
const _: [(); 16] = [(); core::mem::size_of::<ida>()];
const _: [(); 8] = [(); core::mem::align_of::<ida>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct idr {
    _pad_0: [u8; 24],
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 112],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iosys_map {
    _pad_0: [u8; 16],
}
unsafe impl Sync for iosys_map {}
const _: [(); 16] = [(); core::mem::size_of::<iosys_map>()];
const _: [(); 8] = [(); core::mem::align_of::<iosys_map>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kgid_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kgid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kgid_t>()];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kref {
    pub refcount: refcount_struct, // offset=0
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];
const _: [(); 0] = [(); core::mem::offset_of!(kref, refcount)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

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
    _pad_1: [u8; 24],
    pub this_device: *mut device, // offset=48
    _pad_2: [u8; 24],
}
unsafe impl Sync for miscdevice {}
const _: [(); 80] = [(); core::mem::size_of::<miscdevice>()];
const _: [(); 8] = [(); core::mem::align_of::<miscdevice>()];
const _: [(); 0] = [(); core::mem::offset_of!(miscdevice, minor)];
const _: [(); 8] = [(); core::mem::offset_of!(miscdevice, name)];
const _: [(); 16] = [(); core::mem::offset_of!(miscdevice, fops)];
const _: [(); 48] = [(); core::mem::offset_of!(miscdevice, this_device)];

// kernel-abi | clang sizeof=1472 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct mm_struct {
    _pad_0: [u8; 1472],
}
unsafe impl Sync for mm_struct {}
const _: [(); 1472] = [(); core::mem::size_of::<mm_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<mm_struct>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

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
pub struct pdr_handle { _opaque: [u8; 0] }
unsafe impl Sync for pdr_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdr_service { _opaque: [u8; 0] }
unsafe impl Sync for pdr_service {}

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
pub struct qcom_scm_vmperm {
    pub vmid: i32, // offset=0
    pub perm: i32, // offset=4
}
unsafe impl Sync for qcom_scm_vmperm {}
const _: [(); 8] = [(); core::mem::size_of::<qcom_scm_vmperm>()];
const _: [(); 4] = [(); core::mem::align_of::<qcom_scm_vmperm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcom_scm_vmperm, vmid)];
const _: [(); 4] = [(); core::mem::offset_of!(qcom_scm_vmperm, perm)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct refcount_struct {
    pub refs: atomic_t, // offset=0
}
unsafe impl Sync for refcount_struct {}
const _: [(); 4] = [(); core::mem::size_of::<refcount_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<refcount_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(refcount_struct, refs)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 48],
    pub ept: *mut rpmsg_endpoint, // offset=872
    _pad_1: [u8; 16],
}
unsafe impl Sync for rpmsg_device {}
const _: [(); 896] = [(); core::mem::size_of::<rpmsg_device>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device, dev)];
const _: [(); 872] = [(); core::mem::offset_of!(rpmsg_device, ept)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_driver {
    pub drv: device_driver, // offset=0
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut rpmsg_device) -> i32>, // offset=160
    pub remove: Option<unsafe extern "C" fn(*mut rpmsg_device)>, // offset=168
    pub callback: Option<unsafe extern "C" fn(*mut rpmsg_device, *mut core::ffi::c_void, i32, *mut core::ffi::c_void, u32) -> i32>, // offset=176
    _pad_1: [u8; 8],
}
unsafe impl Sync for rpmsg_driver {}
const _: [(); 192] = [(); core::mem::size_of::<rpmsg_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_driver, drv)];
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
    _pad_0: [u8; 1216],
    pub mm: *mut mm_struct, // offset=1216
    _pad_1: [u8; 120],
    pub pid: i32, // offset=1344
    pub tgid: i32, // offset=1348
    _pad_2: [u8; 448],
    pub cred: *const cred, // offset=1800
    _pad_3: [u8; 8],
    pub comm: [u8; 16], // offset=1816
    _pad_4: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1216] = [(); core::mem::offset_of!(task_struct, mm)];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];
const _: [(); 1800] = [(); core::mem::offset_of!(task_struct, cred)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timespec64 {
    pub tv_sec: i64, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    pub vm_start: u64, // offset=0
    pub vm_end: u64, // offset=8
    _pad_0: [u8; 72],
    pub vm_file: *mut file, // offset=88
    _pad_1: [u8; 96],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_area_struct, vm_start)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_area_struct, vm_end)];
const _: [(); 88] = [(); core::mem::offset_of!(vm_area_struct, vm_file)];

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

