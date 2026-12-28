// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gpr_subsys_state
pub const GPR_SUBSYS_DOWN: u32 = 0 as u32;
pub const GPR_SUBSYS_UP: u32 = 1 as u32;
pub const GPR_SUBSYS_LOADED: u32 = 2 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct apm_cmd_header_t {
    pub payload_address_lsw: u32, // offset=0
    pub payload_address_msw: u32, // offset=4
    pub mem_map_handle: u32, // offset=8
    pub payload_size: u32, // offset=12
}
unsafe impl Sync for apm_cmd_header_t {}
const _: [(); 16] = [(); core::mem::size_of::<apm_cmd_header_t>()];
const _: [(); 4] = [(); core::mem::align_of::<apm_cmd_header_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(apm_cmd_header_t, payload_address_lsw)];
const _: [(); 4] = [(); core::mem::offset_of!(apm_cmd_header_t, payload_address_msw)];
const _: [(); 8] = [(); core::mem::offset_of!(apm_cmd_header_t, mem_map_handle)];
const _: [(); 12] = [(); core::mem::offset_of!(apm_cmd_header_t, payload_size)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct apm_module_param_data_t {
    pub module_instance_id: u32, // offset=0
    pub param_id: u32, // offset=4
    pub param_size: u32, // offset=8
    pub error_code: u32, // offset=12
}
unsafe impl Sync for apm_module_param_data_t {}
const _: [(); 16] = [(); core::mem::size_of::<apm_module_param_data_t>()];
const _: [(); 4] = [(); core::mem::align_of::<apm_module_param_data_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(apm_module_param_data_t, module_instance_id)];
const _: [(); 4] = [(); core::mem::offset_of!(apm_module_param_data_t, param_id)];
const _: [(); 8] = [(); core::mem::offset_of!(apm_module_param_data_t, param_size)];
const _: [(); 12] = [(); core::mem::offset_of!(apm_module_param_data_t, error_code)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct atomic_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_clk_cfg_req_param_t {
    pub num_clock_id: u32, // offset=0
}
unsafe impl Sync for audio_hw_clk_cfg_req_param_t {}
const _: [(); 4] = [(); core::mem::size_of::<audio_hw_clk_cfg_req_param_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_clk_cfg_req_param_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_clk_cfg_req_param_t, num_clock_id)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_clk_cfg_t {
    pub clock_id: u32, // offset=0
    pub clock_freq: u32, // offset=4
    pub clock_attri: u32, // offset=8
    pub clock_root: u32, // offset=12
}
unsafe impl Sync for audio_hw_clk_cfg_t {}
const _: [(); 16] = [(); core::mem::size_of::<audio_hw_clk_cfg_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_clk_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_clk_cfg_t, clock_id)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_hw_clk_cfg_t, clock_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_hw_clk_cfg_t, clock_attri)];
const _: [(); 12] = [(); core::mem::offset_of!(audio_hw_clk_cfg_t, clock_root)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_clk_rel_cfg_t {
    pub clock_id: u32, // offset=0
}
unsafe impl Sync for audio_hw_clk_rel_cfg_t {}
const _: [(); 4] = [(); core::mem::size_of::<audio_hw_clk_rel_cfg_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_clk_rel_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_clk_rel_cfg_t, clock_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_codec_op_info_t {
    pub hw_codec_op_id: u32, // offset=0
    pub hw_codec_op_value: u32, // offset=4
}
unsafe impl Sync for audio_hw_codec_op_info_t {}
const _: [(); 8] = [(); core::mem::size_of::<audio_hw_codec_op_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_codec_op_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_codec_op_info_t, hw_codec_op_id)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_hw_codec_op_info_t, hw_codec_op_value)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_codec_reg_info_t {
    pub num_reg_info_t: u32, // offset=0
    pub hw_codec_reg: [audio_hw_codec_reg_op_info_t; 2], // offset=4
}
unsafe impl Sync for audio_hw_codec_reg_info_t {}
const _: [(); 68] = [(); core::mem::size_of::<audio_hw_codec_reg_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_codec_reg_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_codec_reg_info_t, num_reg_info_t)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_hw_codec_reg_info_t, hw_codec_reg)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_hw_codec_reg_op_info_t {
    pub hw_codec_reg_id: u32, // offset=0
    pub hw_codec_reg_addr_msw: u32, // offset=4
    pub hw_codec_reg_addr_lsw: u32, // offset=8
    pub num_ops: u32, // offset=12
    pub hw_codec_op: [audio_hw_codec_op_info_t; 2], // offset=16
}
unsafe impl Sync for audio_hw_codec_reg_op_info_t {}
const _: [(); 32] = [(); core::mem::size_of::<audio_hw_codec_reg_op_info_t>()];
const _: [(); 4] = [(); core::mem::align_of::<audio_hw_codec_reg_op_info_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_hw_codec_reg_op_info_t, hw_codec_reg_id)];
const _: [(); 4] = [(); core::mem::offset_of!(audio_hw_codec_reg_op_info_t, hw_codec_reg_addr_msw)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_hw_codec_reg_op_info_t, hw_codec_reg_addr_lsw)];
const _: [(); 12] = [(); core::mem::offset_of!(audio_hw_codec_reg_op_info_t, num_ops)];
const _: [(); 16] = [(); core::mem::offset_of!(audio_hw_codec_reg_op_info_t, hw_codec_op)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_prm {
    pub adev: *mut gpr_device, // offset=0
    pub wait: wait_queue_head, // offset=8
    pub lock: mutex, // offset=32
    pub resp_received: bool, // offset=56
    _pad_0: [u8; 3],
    pub state: atomic_t, // offset=60
    pub status: atomic_t, // offset=64
    pub lpi_pcm_logging_enable: i32, // offset=68
    pub is_adsp_up: bool, // offset=72
    _pad_1: [u8; 3],
    pub prm_sleep_api_supported: u32, // offset=76
}
unsafe impl Sync for audio_prm {}
const _: [(); 80] = [(); core::mem::size_of::<audio_prm>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_prm>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_prm, adev)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_prm, wait)];
const _: [(); 32] = [(); core::mem::offset_of!(audio_prm, lock)];
const _: [(); 56] = [(); core::mem::offset_of!(audio_prm, resp_received)];
const _: [(); 60] = [(); core::mem::offset_of!(audio_prm, state)];
const _: [(); 64] = [(); core::mem::offset_of!(audio_prm, status)];
const _: [(); 68] = [(); core::mem::offset_of!(audio_prm, lpi_pcm_logging_enable)];
const _: [(); 72] = [(); core::mem::offset_of!(audio_prm, is_adsp_up)];
const _: [(); 76] = [(); core::mem::offset_of!(audio_prm, prm_sleep_api_supported)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_cfg {
    pub clk_id: u32, // offset=0
    pub clk_freq_in_hz: u32, // offset=4
    pub clk_attri: u32, // offset=8
    pub clk_root: u32, // offset=12
}
unsafe impl Sync for clk_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<clk_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<clk_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_cfg, clk_id)];
const _: [(); 4] = [(); core::mem::offset_of!(clk_cfg, clk_freq_in_hz)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_cfg, clk_attri)];
const _: [(); 12] = [(); core::mem::offset_of!(clk_cfg, clk_root)];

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

// kernel-abi | clang sizeof=888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 64],
}
unsafe impl Sync for gpr_device {}
const _: [(); 888] = [(); core::mem::size_of::<gpr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_device, dev)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut gpr_device) -> i32>, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut gpr_device, *mut core::ffi::c_void) -> i32>, // offset=16
    pub driver: device_driver, // offset=24
    _pad_0: [u8; 8],
}
unsafe impl Sync for gpr_driver {}
const _: [(); 184] = [(); core::mem::size_of::<gpr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<gpr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_driver, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr_driver, driver)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gpr_hdr {
    pub header: u32, // offset=0
    pub dst_domain_id: u8, // offset=4
    pub src_domain_id: u8, // offset=5
    _pad_0: [u8; 2],
    pub src_port: u32, // offset=8
    pub dst_port: u32, // offset=12
    pub token: u32, // offset=16
    pub opcode: u32, // offset=20
}
unsafe impl Sync for gpr_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_hdr, header)];
const _: [(); 4] = [(); core::mem::offset_of!(gpr_hdr, dst_domain_id)];
const _: [(); 5] = [(); core::mem::offset_of!(gpr_hdr, src_domain_id)];
const _: [(); 8] = [(); core::mem::offset_of!(gpr_hdr, src_port)];
const _: [(); 12] = [(); core::mem::offset_of!(gpr_hdr, dst_port)];
const _: [(); 16] = [(); core::mem::offset_of!(gpr_hdr, token)];
const _: [(); 20] = [(); core::mem::offset_of!(gpr_hdr, opcode)];

// kernel-abi | clang sizeof=24 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpr_pkt {
    pub hdr: gpr_hdr, // offset=0
    pub payload: [u8; 0], // offset=24
}
unsafe impl Sync for gpr_pkt {}
const _: [(); 24] = [(); core::mem::size_of::<gpr_pkt>()];
const _: [(); 1] = [(); core::mem::align_of::<gpr_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpr_pkt, hdr)];
const _: [(); 24] = [(); core::mem::offset_of!(gpr_pkt, payload)];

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

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct lpass_swr_ear_pa_dep_cfg_t {
    pub ear_pa_enable_pkd_reg_addr: u32, // offset=0
    pub ear_pa_disable_pkd_reg_addr: u32, // offset=4
}
unsafe impl Sync for lpass_swr_ear_pa_dep_cfg_t {}
const _: [(); 8] = [(); core::mem::size_of::<lpass_swr_ear_pa_dep_cfg_t>()];
const _: [(); 1] = [(); core::mem::align_of::<lpass_swr_ear_pa_dep_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_swr_ear_pa_dep_cfg_t, ear_pa_enable_pkd_reg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_swr_ear_pa_dep_cfg_t, ear_pa_disable_pkd_reg_addr)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct lpass_swr_ear_pa_reg_cfg_t {
    pub lpass_cdc_rx0_rx_path_ctl_phy_addr: u32, // offset=0
    pub lpass_wr_fifo_reg_phy_addr: u32, // offset=4
}
unsafe impl Sync for lpass_swr_ear_pa_reg_cfg_t {}
const _: [(); 8] = [(); core::mem::size_of::<lpass_swr_ear_pa_reg_cfg_t>()];
const _: [(); 1] = [(); core::mem::align_of::<lpass_swr_ear_pa_reg_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_swr_ear_pa_reg_cfg_t, lpass_cdc_rx0_rx_path_ctl_phy_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_swr_ear_pa_reg_cfg_t, lpass_wr_fifo_reg_phy_addr)];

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
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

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

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct prm_cmd_release_rsc_t {
    pub payload_header: apm_cmd_header_t, // offset=0
    pub module_payload_0: apm_module_param_data_t, // offset=16
    pub num_clk_id_t: audio_hw_clk_cfg_req_param_t, // offset=32
    pub clock_ids_t: [audio_hw_clk_rel_cfg_t; 1], // offset=36
}
unsafe impl Sync for prm_cmd_release_rsc_t {}
const _: [(); 40] = [(); core::mem::size_of::<prm_cmd_release_rsc_t>()];
const _: [(); 4] = [(); core::mem::align_of::<prm_cmd_release_rsc_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_cmd_release_rsc_t, payload_header)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_cmd_release_rsc_t, module_payload_0)];
const _: [(); 32] = [(); core::mem::offset_of!(prm_cmd_release_rsc_t, num_clk_id_t)];
const _: [(); 36] = [(); core::mem::offset_of!(prm_cmd_release_rsc_t, clock_ids_t)];

// kernel-abi | clang sizeof=100 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct prm_cmd_request_cdc_duty_cycling_t {
    pub payload_header: apm_cmd_header_t, // offset=0
    pub module_payload_0: apm_module_param_data_t, // offset=16
    pub hw_codec_reg_info_t: audio_hw_codec_reg_info_t, // offset=32
}
unsafe impl Sync for prm_cmd_request_cdc_duty_cycling_t {}
const _: [(); 100] = [(); core::mem::size_of::<prm_cmd_request_cdc_duty_cycling_t>()];
const _: [(); 4] = [(); core::mem::align_of::<prm_cmd_request_cdc_duty_cycling_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_cmd_request_cdc_duty_cycling_t, payload_header)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_cmd_request_cdc_duty_cycling_t, module_payload_0)];
const _: [(); 32] = [(); core::mem::offset_of!(prm_cmd_request_cdc_duty_cycling_t, hw_codec_reg_info_t)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct prm_cmd_request_hw_core_t {
    pub payload_header: apm_cmd_header_t, // offset=0
    pub module_payload_0: apm_module_param_data_t, // offset=16
    pub hw_core_id: u32, // offset=32
}
unsafe impl Sync for prm_cmd_request_hw_core_t {}
const _: [(); 36] = [(); core::mem::size_of::<prm_cmd_request_hw_core_t>()];
const _: [(); 4] = [(); core::mem::align_of::<prm_cmd_request_hw_core_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_cmd_request_hw_core_t, payload_header)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_cmd_request_hw_core_t, module_payload_0)];
const _: [(); 32] = [(); core::mem::offset_of!(prm_cmd_request_hw_core_t, hw_core_id)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct prm_cmd_request_rsc_t {
    pub payload_header: apm_cmd_header_t, // offset=0
    pub module_payload_0: apm_module_param_data_t, // offset=16
    pub num_clk_id_t: audio_hw_clk_cfg_req_param_t, // offset=32
    pub clock_ids_t: [audio_hw_clk_cfg_t; 1], // offset=36
}
unsafe impl Sync for prm_cmd_request_rsc_t {}
const _: [(); 52] = [(); core::mem::size_of::<prm_cmd_request_rsc_t>()];
const _: [(); 4] = [(); core::mem::align_of::<prm_cmd_request_rsc_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_cmd_request_rsc_t, payload_header)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_cmd_request_rsc_t, module_payload_0)];
const _: [(); 32] = [(); core::mem::offset_of!(prm_cmd_request_rsc_t, num_clk_id_t)];
const _: [(); 36] = [(); core::mem::offset_of!(prm_cmd_request_rsc_t, clock_ids_t)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct prm_cpu_lpr_request_t {
    pub payload_header: apm_cmd_header_t, // offset=0
    pub module_payload_0: apm_module_param_data_t, // offset=16
    pub lpr_state: u32, // offset=32
}
unsafe impl Sync for prm_cpu_lpr_request_t {}
const _: [(); 36] = [(); core::mem::size_of::<prm_cpu_lpr_request_t>()];
const _: [(); 4] = [(); core::mem::align_of::<prm_cpu_lpr_request_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_cpu_lpr_request_t, payload_header)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_cpu_lpr_request_t, module_payload_0)];
const _: [(); 32] = [(); core::mem::offset_of!(prm_cpu_lpr_request_t, lpr_state)];

// kernel-abi | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct prm_earpa_hw_intf_config {
    pub ear_pa_hw_reg_cfg: lpass_swr_ear_pa_reg_cfg_t, // offset=0
    pub ear_pa_pkd_cfg: lpass_swr_ear_pa_dep_cfg_t, // offset=8
    _pad_0: [u8; 12],
}
unsafe impl Sync for prm_earpa_hw_intf_config {}
const _: [(); 28] = [(); core::mem::size_of::<prm_earpa_hw_intf_config>()];
const _: [(); 1] = [(); core::mem::align_of::<prm_earpa_hw_intf_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, ear_pa_hw_reg_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, ear_pa_pkd_cfg)];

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

