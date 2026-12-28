// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum crm_drv_type
pub const CRM_HW_DRV: u32 = 0 as u32;
pub const CRM_SW_DRV: u32 = 1 as u32;

// enum mmrm_cb_type
pub const MMRM_CLIENT_RESOURCE_VALUE_CHANGE: u32 = 1 as u32;

// enum mmrm_client_priority
pub const MMRM_CLIENT_PRIOR_HIGH: u32 = 1 as u32;
pub const MMRM_CLIENT_PRIOR_LOW: u32 = 2 as u32;

// enum mmrm_client_type
pub const MMRM_CLIENT_CLOCK: u32 = 0 as u32;

// enum mmrm_clk_mgr_scheme
pub const CLK_MGR_SCHEME_SW: u32 = 0 as u32;
pub const CLK_MGR_SCHEME_CXIPEAK: u32 = 1 as u32;

// enum mmrm_crm_drv_type
pub const MMRM_CRM_SW_DRV: u32 = 0 as u32;
pub const MMRM_CRM_HW_DRV: u32 = 1 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_08114d188912 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_08114d188912 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_08114d188912>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_08114d188912>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_08114d20dd97 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_08114d20dd97 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_08114d20dd97>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_08114d20dd97>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_08114d24c66e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_08114d24c66e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_08114d24c66e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_08114d24c66e>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0c2c70f6aada {
    pub desc: mmrm_clk_client_desc,
    pub _kforge_size_pad: [u8; 152],
}
unsafe impl Sync for __anon_rec_0c2c70f6aada {}
const _: [(); 152] = [(); core::mem::size_of::<__anon_rec_0c2c70f6aada>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0c2c70f6aada>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_350204dfb9c2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_350204dfb9c2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_350204dfb9c2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_350204dfb9c2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_350204efdff5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_350204efdff5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_350204efdff5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_350204efdff5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3502050088ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3502050088ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3502050088ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3502050088ff>()];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_44990bc18fd6 {
    pub sw_info: mmrm_sw_clk_mgr_info,
    pub _kforge_size_pad: [u8; 96],
}
unsafe impl Sync for __anon_rec_44990bc18fd6 {}
const _: [(); 96] = [(); core::mem::size_of::<__anon_rec_44990bc18fd6>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_44990bc18fd6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5e020a2a1da5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5e020a2a1da5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5e020a2a1da5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5e020a2a1da5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5e020a31ef53 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5e020a31ef53 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5e020a31ef53>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5e020a31ef53>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5e020a3a43d8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5e020a3a43d8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5e020a3a43d8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5e020a3a43d8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6801ec6b2223 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6801ec6b2223 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6801ec6b2223>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6801ec6b2223>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_df1148142f57 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_df1148142f57 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_df1148142f57>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_df1148142f57>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_df11481d06b3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_df11481d06b3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_df11481d06b3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_df11481d06b3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e301fbf41d71 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e301fbf41d71 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e301fbf41d71>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e301fbf41d71>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_e3e3a62ce44e {
    pub val_chng: mmrm_res_val_chng,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_e3e3a62ce44e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e3e3a62ce44e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e3e3a62ce44e>()];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct corner_info {
    pub name: *const u8, // offset=0
    pub volt_factor: u32, // offset=8
    pub scaling_factor_dyn: u32, // offset=12
    pub scaling_factor_leak: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for corner_info {}
const _: [(); 24] = [(); core::mem::size_of::<corner_info>()];
const _: [(); 8] = [(); core::mem::align_of::<corner_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(corner_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(corner_info, volt_factor)];
const _: [(); 12] = [(); core::mem::offset_of!(corner_info, scaling_factor_dyn)];
const _: [(); 16] = [(); core::mem::offset_of!(corner_info, scaling_factor_leak)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    _pad_0: [u8; 648],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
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
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    _pad_1: [u8; 72],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client {
    pub client_type: u32, // offset=0
    pub client_uid: u32, // offset=4
}
unsafe impl Sync for mmrm_client {}
const _: [(); 8] = [(); core::mem::size_of::<mmrm_client>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client, client_type)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_client, client_uid)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_data {
    pub num_hw_blocks: u32, // offset=0
    pub flags: u32, // offset=4
    pub drv_type: u32, // offset=8
    pub crm_drv_idx: u32, // offset=12
    pub pwr_st: u32, // offset=16
}
unsafe impl Sync for mmrm_client_data {}
const _: [(); 20] = [(); core::mem::size_of::<mmrm_client_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_data, num_hw_blocks)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_client_data, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_data, drv_type)];
const _: [(); 12] = [(); core::mem::offset_of!(mmrm_client_data, crm_drv_idx)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_client_data, pwr_st)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_desc {
    pub client_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub client_info: __anon_rec_0c2c70f6aada, // offset=8
    pub priority: u32, // offset=160
    _pad_1: [u8; 4],
    pub pvt_data: *mut core::ffi::c_void, // offset=168
    pub notifier_callback_fn: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>, // offset=176
}
unsafe impl Sync for mmrm_client_desc {}
const _: [(); 184] = [(); core::mem::size_of::<mmrm_client_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_desc, client_type)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_desc, client_info)];
const _: [(); 160] = [(); core::mem::offset_of!(mmrm_client_desc, priority)];
const _: [(); 168] = [(); core::mem::offset_of!(mmrm_client_desc, pvt_data)];
const _: [(); 176] = [(); core::mem::offset_of!(mmrm_client_desc, notifier_callback_fn)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_notifier_data {
    pub cb_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub cb_data: __anon_rec_e3e3a62ce44e, // offset=8
    pub pvt_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for mmrm_client_notifier_data {}
const _: [(); 32] = [(); core::mem::size_of::<mmrm_client_notifier_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_notifier_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_notifier_data, cb_type)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_notifier_data, cb_data)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_client_notifier_data, pvt_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_res_value {
    pub min: u64, // offset=0
    pub cur: u64, // offset=8
    pub max: u64, // offset=16
}
unsafe impl Sync for mmrm_client_res_value {}
const _: [(); 24] = [(); core::mem::size_of::<mmrm_client_res_value>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_res_value>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_res_value, min)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_res_value, cur)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_client_res_value, max)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_client_desc {
    pub client_domain: u32, // offset=0
    pub client_id: u32, // offset=4
    pub name: [u8; 128], // offset=8
    pub clk: *mut clk, // offset=136
    pub hw_drv_instances: u32, // offset=144
    pub num_pwr_states: u32, // offset=148
}
unsafe impl Sync for mmrm_clk_client_desc {}
const _: [(); 152] = [(); core::mem::size_of::<mmrm_clk_client_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_client_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_client_desc, client_domain)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_clk_client_desc, client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_clk_client_desc, name)];
const _: [(); 136] = [(); core::mem::offset_of!(mmrm_clk_client_desc, clk)];
const _: [(); 144] = [(); core::mem::offset_of!(mmrm_clk_client_desc, hw_drv_instances)];
const _: [(); 148] = [(); core::mem::offset_of!(mmrm_clk_client_desc, num_pwr_states)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_mgr {
    pub lock: mutex, // offset=0
    pub scheme: u32, // offset=24
    _pad_0: [u8; 4],
    pub data: __anon_rec_44990bc18fd6, // offset=32
    pub clk_client_ops: *mut mmrm_clk_mgr_client_ops, // offset=128
}
unsafe impl Sync for mmrm_clk_mgr {}
const _: [(); 136] = [(); core::mem::size_of::<mmrm_clk_mgr>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_mgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_mgr, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_clk_mgr, scheme)];
const _: [(); 32] = [(); core::mem::offset_of!(mmrm_clk_mgr, data)];
const _: [(); 128] = [(); core::mem::offset_of!(mmrm_clk_mgr, clk_client_ops)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_mgr_client_ops {
    pub clk_client_reg: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, mmrm_clk_client_desc, u32, *mut core::ffi::c_void, Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>) -> *mut mmrm_client>, // offset=0
    pub clk_client_dereg: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, *mut mmrm_client) -> i32>, // offset=8
    pub clk_client_setval: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, *mut mmrm_client, *mut mmrm_client_data, u64) -> i32>, // offset=16
    pub clk_client_setval_inrange: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, *mut mmrm_client, *mut mmrm_client_data, *mut mmrm_client_res_value) -> i32>, // offset=24
    pub clk_client_getval: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, *mut mmrm_client, *mut mmrm_client_res_value) -> i32>, // offset=32
    pub clk_print_enabled_client_info: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr, *mut u8, i32) -> i32>, // offset=40
}
unsafe impl Sync for mmrm_clk_mgr_client_ops {}
const _: [(); 48] = [(); core::mem::size_of::<mmrm_clk_mgr_client_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_mgr_client_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_client_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_client_dereg)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_client_setval)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_client_setval_inrange)];
const _: [(); 32] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_client_getval)];
const _: [(); 40] = [(); core::mem::offset_of!(mmrm_clk_mgr_client_ops, clk_print_enabled_client_info)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_mgr_ops {
    pub init_clk_mgr: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub destroy_clk_mgr: Option<unsafe extern "C" fn(*mut mmrm_clk_mgr) -> i32>, // offset=8
}
unsafe impl Sync for mmrm_clk_mgr_ops {}
const _: [(); 16] = [(); core::mem::size_of::<mmrm_clk_mgr_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_mgr_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_mgr_ops, init_clk_mgr)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_clk_mgr_ops, destroy_clk_mgr)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_platform_resources {
    pub pdev: *mut platform_device, // offset=0
    pub scheme: u32, // offset=8
    pub clsid_threshold_clients: [u32; 5], // offset=12
    pub throttle_clients_data_length: u16, // offset=32
    _pad_0: [u8; 6],
    pub corner_set: voltage_corner_set, // offset=40
    pub nom_clk_set: nom_clk_src_set, // offset=56
    pub peak_threshold: u32, // offset=72
    _pad_1: [u8; 4],
}
unsafe impl Sync for mmrm_clk_platform_resources {}
const _: [(); 80] = [(); core::mem::size_of::<mmrm_clk_platform_resources>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_platform_resources>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, scheme)];
const _: [(); 12] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, clsid_threshold_clients)];
const _: [(); 32] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, throttle_clients_data_length)];
const _: [(); 40] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, corner_set)];
const _: [(); 56] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, nom_clk_set)];
const _: [(); 72] = [(); core::mem::offset_of!(mmrm_clk_platform_resources, peak_threshold)];

// module-local | clang sizeof=132 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_common_data {
    pub key: [u8; 128], // offset=0
    pub value: i32, // offset=128
}
unsafe impl Sync for mmrm_common_data {}
const _: [(); 132] = [(); core::mem::size_of::<mmrm_common_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_common_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_common_data, key)];
const _: [(); 128] = [(); core::mem::offset_of!(mmrm_common_data, value)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_driver_data {
    pub platform_data: *mut mmrm_platform_data, // offset=0
    pub is_clk_scaling_supported: bool, // offset=8
    _pad_0: [u8; 7],
    pub clk_res: mmrm_clk_platform_resources, // offset=16
    pub clk_mgr: *mut mmrm_clk_mgr, // offset=96
    pub clk_mgr_ops: *mut mmrm_clk_mgr_ops, // offset=104
    pub debugfs_root: *mut dentry, // offset=112
}
unsafe impl Sync for mmrm_driver_data {}
const _: [(); 120] = [(); core::mem::size_of::<mmrm_driver_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_driver_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_driver_data, platform_data)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_driver_data, is_clk_scaling_supported)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_driver_data, clk_res)];
const _: [(); 96] = [(); core::mem::offset_of!(mmrm_driver_data, clk_mgr)];
const _: [(); 104] = [(); core::mem::offset_of!(mmrm_driver_data, clk_mgr_ops)];
const _: [(); 112] = [(); core::mem::offset_of!(mmrm_driver_data, debugfs_root)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_platform_data {
    pub common_data: *mut mmrm_common_data, // offset=0
    pub throttle_clk_clients_data: *mut mmrm_throttle_clients_data, // offset=8
    pub common_data_length: u32, // offset=16
    pub throttle_clk_clients_data_length: u16, // offset=20
    _pad_0: [u8; 2],
    pub scheme: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for mmrm_platform_data {}
const _: [(); 32] = [(); core::mem::size_of::<mmrm_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_platform_data, common_data)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_platform_data, throttle_clk_clients_data)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_platform_data, common_data_length)];
const _: [(); 20] = [(); core::mem::offset_of!(mmrm_platform_data, throttle_clk_clients_data_length)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_platform_data, scheme)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_res_val_chng {
    pub old_val: u64, // offset=0
    pub new_val: u64, // offset=8
}
unsafe impl Sync for mmrm_res_val_chng {}
const _: [(); 16] = [(); core::mem::size_of::<mmrm_res_val_chng>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_res_val_chng>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_res_val_chng, old_val)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_res_val_chng, new_val)];

// module-local | clang sizeof=488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_sw_clk_client_tbl_entry {
    pub name: [u8; 128], // offset=0
    pub clk: *mut clk, // offset=128
    pub pri: u32, // offset=136
    _pad_0: [u8; 4],
    pub pvt_data: *mut core::ffi::c_void, // offset=144
    pub notifier_cb_fn: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>, // offset=152
    pub clk_src_id: u32, // offset=160
    pub pass_through: bool, // offset=164
    _pad_1: [u8; 3],
    pub min_level: u32, // offset=168
    pub max_level: u32, // offset=172
    pub max_num_hw_blocks: u32, // offset=176
    _pad_2: [u8; 4],
    pub freq: [u64; 6], // offset=184
    pub dyn_pwr: [u32; 6], // offset=232
    pub leak_pwr: [u32; 6], // offset=256
    pub current_ma: [[u32; 6]; 6], // offset=280
    pub client: *mut mmrm_client, // offset=424
    pub clk_rate: u64, // offset=432
    pub vdd_level: u32, // offset=440
    pub reserve: bool, // offset=444
    _pad_3: [u8; 3],
    pub ref_count: u32, // offset=448
    pub num_hw_blocks: u32, // offset=452
    pub is_crm_client: bool, // offset=456
    _pad_4: [u8; 3],
    pub hw_drv_instances: u32, // offset=460
    pub num_pwr_states: u32, // offset=464
    pub max_rate_idx: u32, // offset=468
    pub crm_client_tbl_size: u32, // offset=472
    _pad_5: [u8; 4],
    pub crm_client_tbl: *mut u64, // offset=480
}
unsafe impl Sync for mmrm_sw_clk_client_tbl_entry {}
const _: [(); 488] = [(); core::mem::size_of::<mmrm_sw_clk_client_tbl_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_sw_clk_client_tbl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, name)];
const _: [(); 128] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, clk)];
const _: [(); 136] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, pri)];
const _: [(); 144] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, pvt_data)];
const _: [(); 152] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, notifier_cb_fn)];
const _: [(); 160] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, clk_src_id)];
const _: [(); 164] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, pass_through)];
const _: [(); 168] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, min_level)];
const _: [(); 172] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, max_level)];
const _: [(); 176] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, max_num_hw_blocks)];
const _: [(); 184] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, freq)];
const _: [(); 232] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, dyn_pwr)];
const _: [(); 256] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, leak_pwr)];
const _: [(); 280] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, current_ma)];
const _: [(); 424] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, client)];
const _: [(); 432] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, clk_rate)];
const _: [(); 440] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, vdd_level)];
const _: [(); 444] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, reserve)];
const _: [(); 448] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, ref_count)];
const _: [(); 452] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, num_hw_blocks)];
const _: [(); 456] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, is_crm_client)];
const _: [(); 460] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, hw_drv_instances)];
const _: [(); 464] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, num_pwr_states)];
const _: [(); 468] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, max_rate_idx)];
const _: [(); 472] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, crm_client_tbl_size)];
const _: [(); 480] = [(); core::mem::offset_of!(mmrm_sw_clk_client_tbl_entry, crm_client_tbl)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_sw_clk_mgr_info {
    pub driver_data: *mut core::ffi::c_void, // offset=0
    pub clk_client_tbl: *mut mmrm_sw_clk_client_tbl_entry, // offset=8
    pub tot_clk_clients: u32, // offset=16
    pub enabled_clk_clients: u32, // offset=20
    pub throttle_clients_info: [mmrm_throttle_info; 5], // offset=24
    pub throttle_clients_data_length: u16, // offset=64
    _pad_0: [u8; 2],
    pub peak_cur_data: mmrm_sw_peak_current_data, // offset=68
    pub throttled_clients: list_head, // offset=80
}
unsafe impl Sync for mmrm_sw_clk_mgr_info {}
const _: [(); 96] = [(); core::mem::size_of::<mmrm_sw_clk_mgr_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_sw_clk_mgr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, driver_data)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, clk_client_tbl)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, tot_clk_clients)];
const _: [(); 20] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, enabled_clk_clients)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, throttle_clients_info)];
const _: [(); 64] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, throttle_clients_data_length)];
const _: [(); 68] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, peak_cur_data)];
const _: [(); 80] = [(); core::mem::offset_of!(mmrm_sw_clk_mgr_info, throttled_clients)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_sw_peak_current_data {
    pub threshold: u32, // offset=0
    pub aggreg_val: u32, // offset=4
    pub aggreg_level: u32, // offset=8
}
unsafe impl Sync for mmrm_sw_peak_current_data {}
const _: [(); 12] = [(); core::mem::size_of::<mmrm_sw_peak_current_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_sw_peak_current_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_sw_peak_current_data, threshold)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_sw_peak_current_data, aggreg_val)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_sw_peak_current_data, aggreg_level)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_sw_throttled_clients_data {
    pub list: list_head, // offset=0
    pub table_id: u32, // offset=16
    pub delta_cu_ma: u32, // offset=20
    pub prev_vdd_level: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for mmrm_sw_throttled_clients_data {}
const _: [(); 32] = [(); core::mem::size_of::<mmrm_sw_throttled_clients_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_sw_throttled_clients_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_sw_throttled_clients_data, list)];
const _: [(); 16] = [(); core::mem::offset_of!(mmrm_sw_throttled_clients_data, table_id)];
const _: [(); 20] = [(); core::mem::offset_of!(mmrm_sw_throttled_clients_data, delta_cu_ma)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_sw_throttled_clients_data, prev_vdd_level)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_throttle_clients_data {
    pub domain: u32, // offset=0
    pub id: u32, // offset=4
}
unsafe impl Sync for mmrm_throttle_clients_data {}
const _: [(); 8] = [(); core::mem::size_of::<mmrm_throttle_clients_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_throttle_clients_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_throttle_clients_data, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_throttle_clients_data, id)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_throttle_info {
    pub csid_throttle_client: u32, // offset=0
    pub tbl_entry_id: u16, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for mmrm_throttle_info {}
const _: [(); 8] = [(); core::mem::size_of::<mmrm_throttle_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_throttle_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_throttle_info, csid_throttle_client)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_throttle_info, tbl_entry_id)];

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

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nom_clk_src_info {
    pub domain: u32, // offset=0
    pub clk_src_id: u32, // offset=4
    pub nom_dyn_pwr: u32, // offset=8
    pub nom_leak_pwr: u32, // offset=12
    pub num_hw_block: u32, // offset=16
}
unsafe impl Sync for nom_clk_src_info {}
const _: [(); 20] = [(); core::mem::size_of::<nom_clk_src_info>()];
const _: [(); 4] = [(); core::mem::align_of::<nom_clk_src_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nom_clk_src_info, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(nom_clk_src_info, clk_src_id)];
const _: [(); 8] = [(); core::mem::offset_of!(nom_clk_src_info, nom_dyn_pwr)];
const _: [(); 12] = [(); core::mem::offset_of!(nom_clk_src_info, nom_leak_pwr)];
const _: [(); 16] = [(); core::mem::offset_of!(nom_clk_src_info, num_hw_block)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nom_clk_src_set {
    pub clk_src_tbl: *mut nom_clk_src_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for nom_clk_src_set {}
const _: [(); 16] = [(); core::mem::size_of::<nom_clk_src_set>()];
const _: [(); 8] = [(); core::mem::align_of::<nom_clk_src_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(nom_clk_src_set, clk_src_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(nom_clk_src_set, count)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct voltage_corner_set {
    pub corner_tbl: *mut corner_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for voltage_corner_set {}
const _: [(); 16] = [(); core::mem::size_of::<voltage_corner_set>()];
const _: [(); 8] = [(); core::mem::align_of::<voltage_corner_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(voltage_corner_set, corner_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(voltage_corner_set, count)];

