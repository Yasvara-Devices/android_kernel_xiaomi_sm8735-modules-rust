// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_hw_core
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_hw_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t32_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c0_t32_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_1_0_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((127 as i32)) as u32);
__init.rb_num_fifo = (((1 as i32)) as u32);
__init.rb_next_fifo_shift = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_1_1_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((127 as i32)) as u32);
__init.rb_num_fifo = (((1 as i32)) as u32);
__init.rb_next_fifo_shift = (0 as u32);
__init } };
    pub static mut cdm_hw_1_1_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (((((&raw mut (cdm_hw_1_1_titan_version))) as *mut cam_version_reg)) as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (0 as u32);
__init.irq_context_status = (0 as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_1_1_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_1_1_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_1_1_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_1_1_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_1_1_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_1_1_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_1_1_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_1_1_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_1_1_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_1_1_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_1_1_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_1_1_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[10] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[11] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.perf_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_regs);
__init.icl_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_icl_regs);
__init.spare = (((508 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_1_titan_version: cam_version_reg = unsafe { { let mut __init: cam_version_reg = core::mem::zeroed();
__init.hw_version = (((4 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_1_1_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_1_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_1_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_1_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((1 as i32)) as u32);
__init.num_bl_fifo_irq = (((1 as i32)) as u32);
__init.num_bl_pending_req_reg = (((1 as i32)) as u32);
__init.num_scratch_reg = (((8 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_1_1_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_1_1_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_1_1_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_1_1_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_1_1_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_1_2_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((127 as i32)) as u32);
__init.rb_num_fifo = (((1 as i32)) as u32);
__init.rb_next_fifo_shift = (0 as u32);
__init } };
    pub static mut cdm_hw_1_2_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (((((&raw mut (cdm_hw_1_2_titan_version))) as *mut cam_version_reg)) as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (0 as u32);
__init.irq_context_status = (0 as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_1_2_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_1_2_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_1_2_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_1_2_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_1_2_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_1_2_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_1_2_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_1_2_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_1_2_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_1_2_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_1_2_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_1_2_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[10] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[11] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.perf_reg = (((((&raw mut (cdm_1_2_perf))) as *mut cam_cdm_perf_regs)) as *const cam_cdm_perf_regs);
__init.icl_reg = (((((&raw mut (cdm_1_2_icl))) as *mut cam_cdm_icl_regs)) as *const cam_cdm_icl_regs);
__init.spare = (((508 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_2_titan_version: cam_version_reg = unsafe { { let mut __init: cam_version_reg = core::mem::zeroed();
__init.hw_version = (((4 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_perf: cam_cdm_perf_regs = unsafe { { let mut __init: cam_cdm_perf_regs = core::mem::zeroed();
__init.count_cfg_0 = (((384 as i32)) as u32);
__init.always_count_val = (((388 as i32)) as u32);
__init.busy_count_val = (((392 as i32)) as u32);
__init.stall_axi_count_val = (((396 as i32)) as u32);
__init.count_status = (((400 as i32)) as u32);
__init } };
    pub static mut cdm_1_2_icl: cam_cdm_icl_regs = unsafe { { let mut __init: cam_cdm_icl_regs = core::mem::zeroed();
__init.data_regs = (((&raw mut (cdm_1_2_icl_data))) as *mut cam_cdm_icl_data_regs);
__init.misc_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_icl_misc_regs);
__init } };
    pub static mut cdm_1_2_icl_data: cam_cdm_icl_data_regs = unsafe { { let mut __init: cam_cdm_icl_data_regs = core::mem::zeroed();
__init.icl_last_data_0 = (((448 as i32)) as u32);
__init.icl_last_data_1 = (((452 as i32)) as u32);
__init.icl_last_data_2 = (((456 as i32)) as u32);
__init.icl_inv_data = (((460 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_2_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_2_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_2_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((1 as i32)) as u32);
__init.num_bl_fifo_irq = (((1 as i32)) as u32);
__init.num_bl_pending_req_reg = (((1 as i32)) as u32);
__init.num_scratch_reg = (((8 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_1_2_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_1_2_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_1_2_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_1_2_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_1_2_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_0_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_0_bl_pending_req1: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((112 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (0 as u32);
__init.irq_context_status = (0 as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_2_0_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (((((&raw mut (cdm_hw_2_0_bl_pending_req1))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_2_0_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_2_0_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_2_0_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (((((&raw mut (cdm_2_0_perf_mon1))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_2_0_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_2_0_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_2_0_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_2_0_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_2_0_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_2_0_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_2_0_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_2_0_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (((((&raw mut (cdm_2_0_scratch_reg8))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[9] = (((((&raw mut (cdm_2_0_scratch_reg9))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[10] = (((((&raw mut (cdm_2_0_scratch_reg10))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[11] = (((((&raw mut (cdm_2_0_scratch_reg11))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.perf_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_regs);
__init.icl_reg = (((((&raw mut (cdm_2_0_icl))) as *mut cam_cdm_icl_regs)) as *const cam_cdm_icl_regs);
__init.spare = (((508 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_perf_mon1: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((288 as i32)) as u32);
__init.perf_mon_0 = (((292 as i32)) as u32);
__init.perf_mon_1 = (((296 as i32)) as u32);
__init.perf_mon_2 = (((300 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg8: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((176 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg9: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((180 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg10: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((184 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_scratch_reg11: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((188 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_icl: cam_cdm_icl_regs = unsafe { { let mut __init: cam_cdm_icl_regs = core::mem::zeroed();
__init.data_regs = (((&raw mut (cdm_2_0_icl_data))) as *mut cam_cdm_icl_data_regs);
__init.misc_regs = (((&raw mut (cdm_2_0_icl_misc))) as *mut cam_cdm_icl_misc_regs);
__init } };
    pub static mut cdm_2_0_icl_data: cam_cdm_icl_data_regs = unsafe { { let mut __init: cam_cdm_icl_data_regs = core::mem::zeroed();
__init.icl_last_data_0 = (((448 as i32)) as u32);
__init.icl_last_data_1 = (((452 as i32)) as u32);
__init.icl_last_data_2 = (((456 as i32)) as u32);
__init.icl_inv_data = (((460 as i32)) as u32);
__init } };
    pub static mut cdm_2_0_icl_misc: cam_cdm_icl_misc_regs = unsafe { { let mut __init: cam_cdm_icl_misc_regs = core::mem::zeroed();
__init.icl_inv_bl_addr = (((464 as i32)) as u32);
__init.icl_status = (((468 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_bl_fifo1: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((336 as i32)) as u32);
__init.bl_fifo_len = (((340 as i32)) as u32);
__init.bl_fifo_store = (((344 as i32)) as u32);
__init.bl_fifo_cfg = (((348 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_bl_fifo2: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((592 as i32)) as u32);
__init.bl_fifo_len = (((596 as i32)) as u32);
__init.bl_fifo_store = (((600 as i32)) as u32);
__init.bl_fifo_cfg = (((604 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_bl_fifo3: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((848 as i32)) as u32);
__init.bl_fifo_len = (((852 as i32)) as u32);
__init.bl_fifo_store = (((856 as i32)) as u32);
__init.bl_fifo_cfg = (((860 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_irq1: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((304 as i32)) as u32);
__init.irq_clear = (((308 as i32)) as u32);
__init.irq_clear_cmd = (((312 as i32)) as u32);
__init.irq_set = (((316 as i32)) as u32);
__init.irq_set_cmd = (((320 as i32)) as u32);
__init.irq_status = (((324 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_irq2: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((560 as i32)) as u32);
__init.irq_clear = (((564 as i32)) as u32);
__init.irq_clear_cmd = (((568 as i32)) as u32);
__init.irq_set = (((572 as i32)) as u32);
__init.irq_set_cmd = (((576 as i32)) as u32);
__init.irq_status = (((580 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_irq3: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((816 as i32)) as u32);
__init.irq_clear = (((820 as i32)) as u32);
__init.irq_clear_cmd = (((824 as i32)) as u32);
__init.irq_set = (((828 as i32)) as u32);
__init.irq_set_cmd = (((832 as i32)) as u32);
__init.irq_status = (((836 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_0_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((4 as i32)) as u32);
__init.num_bl_fifo_irq = (((4 as i32)) as u32);
__init.num_bl_pending_req_reg = (((2 as i32)) as u32);
__init.num_scratch_reg = (((12 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_2_0_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_2_0_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_2_0_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (((((&raw mut (cdm_hw_2_0_bl_fifo1))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (((((&raw mut (cdm_hw_2_0_bl_fifo2))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (((((&raw mut (cdm_hw_2_0_bl_fifo3))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_2_0_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (((((&raw mut (cdm_hw_2_0_irq1))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (((((&raw mut (cdm_hw_2_0_irq2))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (((((&raw mut (cdm_hw_2_0_irq3))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_2_0_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_1_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_1_bl_pending_req1: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((112 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (0 as u32);
__init.irq_context_status = (((44 as i32)) as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_2_1_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (((((&raw mut (cdm_hw_2_1_bl_pending_req1))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_2_1_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_2_1_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_2_1_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (((((&raw mut (cdm_2_1_perf_mon1))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_2_1_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_2_1_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_2_1_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_2_1_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_2_1_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_2_1_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_2_1_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_2_1_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (((((&raw mut (cdm_2_1_scratch_reg8))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[9] = (((((&raw mut (cdm_2_1_scratch_reg9))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[10] = (((((&raw mut (cdm_2_1_scratch_reg10))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[11] = (((((&raw mut (cdm_2_1_scratch_reg11))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.perf_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_regs);
__init.icl_reg = (((((&raw mut (cdm_2_1_icl))) as *mut cam_cdm_icl_regs)) as *const cam_cdm_icl_regs);
__init.spare = (((1020 as i32)) as u32);
__init.priority_group_bit_offset = (((20 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_perf_mon1: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((288 as i32)) as u32);
__init.perf_mon_0 = (((292 as i32)) as u32);
__init.perf_mon_1 = (((296 as i32)) as u32);
__init.perf_mon_2 = (((300 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg8: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((176 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg9: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((180 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg10: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((184 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_scratch_reg11: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((188 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_icl: cam_cdm_icl_regs = unsafe { { let mut __init: cam_cdm_icl_regs = core::mem::zeroed();
__init.data_regs = (((&raw mut (cdm_2_1_icl_data))) as *mut cam_cdm_icl_data_regs);
__init.misc_regs = (((&raw mut (cdm_2_1_icl_misc))) as *mut cam_cdm_icl_misc_regs);
__init } };
    pub static mut cdm_2_1_icl_data: cam_cdm_icl_data_regs = unsafe { { let mut __init: cam_cdm_icl_data_regs = core::mem::zeroed();
__init.icl_last_data_0 = (((448 as i32)) as u32);
__init.icl_last_data_1 = (((452 as i32)) as u32);
__init.icl_last_data_2 = (((456 as i32)) as u32);
__init.icl_inv_data = (((460 as i32)) as u32);
__init } };
    pub static mut cdm_2_1_icl_misc: cam_cdm_icl_misc_regs = unsafe { { let mut __init: cam_cdm_icl_misc_regs = core::mem::zeroed();
__init.icl_inv_bl_addr = (((464 as i32)) as u32);
__init.icl_status = (((472 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_bl_fifo1: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((336 as i32)) as u32);
__init.bl_fifo_len = (((340 as i32)) as u32);
__init.bl_fifo_store = (((344 as i32)) as u32);
__init.bl_fifo_cfg = (((348 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_bl_fifo2: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((592 as i32)) as u32);
__init.bl_fifo_len = (((596 as i32)) as u32);
__init.bl_fifo_store = (((600 as i32)) as u32);
__init.bl_fifo_cfg = (((604 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_bl_fifo3: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((848 as i32)) as u32);
__init.bl_fifo_len = (((852 as i32)) as u32);
__init.bl_fifo_store = (((856 as i32)) as u32);
__init.bl_fifo_cfg = (((860 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_irq1: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((304 as i32)) as u32);
__init.irq_clear = (((308 as i32)) as u32);
__init.irq_clear_cmd = (((312 as i32)) as u32);
__init.irq_set = (((316 as i32)) as u32);
__init.irq_set_cmd = (((320 as i32)) as u32);
__init.irq_status = (((324 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_irq2: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((560 as i32)) as u32);
__init.irq_clear = (((564 as i32)) as u32);
__init.irq_clear_cmd = (((568 as i32)) as u32);
__init.irq_set = (((572 as i32)) as u32);
__init.irq_set_cmd = (((576 as i32)) as u32);
__init.irq_status = (((580 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_irq3: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((816 as i32)) as u32);
__init.irq_clear = (((820 as i32)) as u32);
__init.irq_clear_cmd = (((824 as i32)) as u32);
__init.irq_set = (((828 as i32)) as u32);
__init.irq_set_cmd = (((832 as i32)) as u32);
__init.irq_status = (((836 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_1_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((4 as i32)) as u32);
__init.num_bl_fifo_irq = (((4 as i32)) as u32);
__init.num_bl_pending_req_reg = (((2 as i32)) as u32);
__init.num_scratch_reg = (((12 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_2_1_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_2_1_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_2_1_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (((((&raw mut (cdm_hw_2_1_bl_fifo1))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (((((&raw mut (cdm_hw_2_1_bl_fifo2))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (((((&raw mut (cdm_hw_2_1_bl_fifo3))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_2_1_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (((((&raw mut (cdm_hw_2_1_irq1))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (((((&raw mut (cdm_hw_2_1_irq2))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (((((&raw mut (cdm_hw_2_1_irq3))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_2_1_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_2_bl_pending_req0: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((108 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cdm_hw_2_2_bl_pending_req1: cam_cdm_bl_pending_req_reg_params = unsafe { { let mut __init: cam_cdm_bl_pending_req_reg_params = core::mem::zeroed();
__init.rb_offset = (((112 as i32)) as u32);
__init.rb_mask = (((511 as i32)) as u32);
__init.rb_num_fifo = (((2 as i32)) as u32);
__init.rb_next_fifo_shift = (((16 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (((40 as i32)) as u32);
__init.irq_context_status = (((44 as i32)) as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_2_2_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (((((&raw mut (cdm_hw_2_2_bl_pending_req1))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_2_2_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_2_2_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_2_2_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (((((&raw mut (cdm_2_2_perf_mon1))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_2_2_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_2_2_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_2_2_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_2_2_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_2_2_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_2_2_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_2_2_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_2_2_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (((((&raw mut (cdm_2_2_scratch_reg8))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[9] = (((((&raw mut (cdm_2_2_scratch_reg9))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[10] = (((((&raw mut (cdm_2_2_scratch_reg10))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[11] = (((((&raw mut (cdm_2_2_scratch_reg11))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.perf_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_regs);
__init.icl_reg = (((((&raw mut (cdm_2_2_icl))) as *mut cam_cdm_icl_regs)) as *const cam_cdm_icl_regs);
__init.spare = (((1020 as i32)) as u32);
__init.priority_group_bit_offset = (((20 as i32)) as u32);
__init.pause_core_done_mask = (((2 as i32)) as u32);
__init.pause_core_enable_mask = (((2 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_perf_mon1: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((288 as i32)) as u32);
__init.perf_mon_0 = (((292 as i32)) as u32);
__init.perf_mon_1 = (((296 as i32)) as u32);
__init.perf_mon_2 = (((300 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg8: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((176 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg9: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((180 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg10: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((184 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_scratch_reg11: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((188 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_icl: cam_cdm_icl_regs = unsafe { { let mut __init: cam_cdm_icl_regs = core::mem::zeroed();
__init.data_regs = (((&raw mut (cdm_2_2_icl_data))) as *mut cam_cdm_icl_data_regs);
__init.misc_regs = (((&raw mut (cdm_2_2_icl_misc))) as *mut cam_cdm_icl_misc_regs);
__init } };
    pub static mut cdm_2_2_icl_data: cam_cdm_icl_data_regs = unsafe { { let mut __init: cam_cdm_icl_data_regs = core::mem::zeroed();
__init.icl_last_data_0 = (((448 as i32)) as u32);
__init.icl_last_data_1 = (((452 as i32)) as u32);
__init.icl_last_data_2 = (((456 as i32)) as u32);
__init.icl_inv_data = (((460 as i32)) as u32);
__init } };
    pub static mut cdm_2_2_icl_misc: cam_cdm_icl_misc_regs = unsafe { { let mut __init: cam_cdm_icl_misc_regs = core::mem::zeroed();
__init.icl_inv_bl_addr = (((464 as i32)) as u32);
__init.icl_status = (((472 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_bl_fifo1: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((336 as i32)) as u32);
__init.bl_fifo_len = (((340 as i32)) as u32);
__init.bl_fifo_store = (((344 as i32)) as u32);
__init.bl_fifo_cfg = (((348 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_bl_fifo2: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((592 as i32)) as u32);
__init.bl_fifo_len = (((596 as i32)) as u32);
__init.bl_fifo_store = (((600 as i32)) as u32);
__init.bl_fifo_cfg = (((604 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_bl_fifo3: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((848 as i32)) as u32);
__init.bl_fifo_len = (((852 as i32)) as u32);
__init.bl_fifo_store = (((856 as i32)) as u32);
__init.bl_fifo_cfg = (((860 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_irq1: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((304 as i32)) as u32);
__init.irq_clear = (((308 as i32)) as u32);
__init.irq_clear_cmd = (((312 as i32)) as u32);
__init.irq_set = (((316 as i32)) as u32);
__init.irq_set_cmd = (((320 as i32)) as u32);
__init.irq_status = (((324 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_irq2: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((560 as i32)) as u32);
__init.irq_clear = (((564 as i32)) as u32);
__init.irq_clear_cmd = (((568 as i32)) as u32);
__init.irq_set = (((572 as i32)) as u32);
__init.irq_set_cmd = (((576 as i32)) as u32);
__init.irq_status = (((580 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_irq3: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((816 as i32)) as u32);
__init.irq_clear = (((820 as i32)) as u32);
__init.irq_clear_cmd = (((824 as i32)) as u32);
__init.irq_set = (((828 as i32)) as u32);
__init.irq_set_cmd = (((832 as i32)) as u32);
__init.irq_status = (((836 as i32)) as u32);
__init } };
    pub static mut cdm_hw_2_2_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((4 as i32)) as u32);
__init.num_bl_fifo_irq = (((4 as i32)) as u32);
__init.num_bl_pending_req_reg = (((2 as i32)) as u32);
__init.num_scratch_reg = (((12 as i32)) as u32);
__init.capabilities = (((1 as u64)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_2_2_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_2_2_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_2_2_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (((((&raw mut (cdm_hw_2_2_bl_fifo1))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (((((&raw mut (cdm_hw_2_2_bl_fifo2))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (((((&raw mut (cdm_hw_2_2_bl_fifo3))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_2_2_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (((((&raw mut (cdm_hw_2_2_irq1))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (((((&raw mut (cdm_hw_2_2_irq2))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (((((&raw mut (cdm_hw_2_2_irq3))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_2_2_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    pub static mut cam_cdm_1_0_reg_offset: cam_cdm_hw_reg_offset = unsafe { { let mut __init: cam_cdm_hw_reg_offset = core::mem::zeroed();
__init.cmn_reg = (((((&raw mut (cdm_hw_1_0_cmn_reg_offset))) as *mut cam_cdm_common_regs)) as *const cam_cdm_common_regs);
__init.bl_fifo_reg[0] = (((((&raw mut (cdm_hw_1_0_bl_fifo0))) as *mut cam_cdm_bl_fifo_regs)) as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.bl_fifo_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_fifo_regs);
__init.irq_reg[0] = (((((&raw mut (cdm_hw_1_0_irq0))) as *mut cam_cdm_irq_regs)) as *const cam_cdm_irq_regs);
__init.irq_reg[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.irq_reg[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_irq_regs);
__init.reg_data = (((((&raw mut (cdm_hw_1_0_cmn_reg_data))) as *mut cam_cdm_common_reg_data)) as *const cam_cdm_common_reg_data);
__init } };
    pub static mut cdm_hw_1_0_cmn_reg_offset: cam_cdm_common_regs = unsafe { { let mut __init: cam_cdm_common_regs = core::mem::zeroed();
__init.cdm_hw_version = (0 as u32);
__init.cam_version = (((((&raw mut (cdm_hw_1_0_titan_version))) as *mut cam_version_reg)) as *const cam_version_reg);
__init.rst_cmd = (((16 as i32)) as u32);
__init.cgc_cfg = (((20 as i32)) as u32);
__init.core_cfg = (((24 as i32)) as u32);
__init.core_en = (((28 as i32)) as u32);
__init.fe_cfg = (((32 as i32)) as u32);
__init.cdm_status = (0 as u32);
__init.irq_context_status = (0 as u32);
__init.bl_fifo_rb = (((96 as i32)) as u32);
__init.bl_fifo_base_rb = (((100 as i32)) as u32);
__init.bl_fifo_len_rb = (((104 as i32)) as u32);
__init.usr_data = (((128 as i32)) as u32);
__init.wait_status = (((132 as i32)) as u32);
__init.last_ahb_addr = (((208 as i32)) as u32);
__init.last_ahb_data = (((212 as i32)) as u32);
__init.core_debug = (((216 as i32)) as u32);
__init.last_ahb_err_addr = (((224 as i32)) as u32);
__init.last_ahb_err_data = (((228 as i32)) as u32);
__init.current_bl_base = (((232 as i32)) as u32);
__init.current_bl_len = (((236 as i32)) as u32);
__init.current_used_ahb_base = (((240 as i32)) as u32);
__init.debug_status = (((244 as i32)) as u32);
__init.bus_misr_cfg0 = (((256 as i32)) as u32);
__init.bus_misr_cfg1 = (((260 as i32)) as u32);
__init.bus_misr_rd_val = (((264 as i32)) as u32);
__init.pending_req[0] = (((((&raw mut (cdm_hw_1_0_bl_pending_req0))) as *mut cam_cdm_bl_pending_req_reg_params)) as *const cam_cdm_bl_pending_req_reg_params);
__init.pending_req[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_bl_pending_req_reg_params);
__init.comp_wait[0] = (((((&raw mut (cdm_1_0_comp_wait_status0))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.comp_wait[1] = (((((&raw mut (cdm_1_0_comp_wait_status1))) as *mut cam_cdm_comp_wait_status)) as *const cam_cdm_comp_wait_status);
__init.perf_mon[0] = (((((&raw mut (cdm_1_0_perf_mon0))) as *mut cam_cdm_perf_mon_regs)) as *const cam_cdm_perf_mon_regs);
__init.perf_mon[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_mon_regs);
__init.scratch[0] = (((((&raw mut (cdm_1_0_scratch_reg0))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[1] = (((((&raw mut (cdm_1_0_scratch_reg1))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[2] = (((((&raw mut (cdm_1_0_scratch_reg2))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[3] = (((((&raw mut (cdm_1_0_scratch_reg3))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[4] = (((((&raw mut (cdm_1_0_scratch_reg4))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[5] = (((((&raw mut (cdm_1_0_scratch_reg5))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[6] = (((((&raw mut (cdm_1_0_scratch_reg6))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[7] = (((((&raw mut (cdm_1_0_scratch_reg7))) as *mut cam_cdm_scratch_reg)) as *const cam_cdm_scratch_reg);
__init.scratch[8] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[10] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.scratch[11] = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_scratch_reg);
__init.perf_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_perf_regs);
__init.icl_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_cdm_icl_regs);
__init.spare = (((512 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_0_titan_version: cam_version_reg = unsafe { { let mut __init: cam_version_reg = core::mem::zeroed();
__init.hw_version = (((4 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_comp_wait_status0: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((136 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_comp_wait_status1: cam_cdm_comp_wait_status = unsafe { { let mut __init: cam_cdm_comp_wait_status = core::mem::zeroed();
__init.comp_wait_status = (((140 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_perf_mon0: cam_cdm_perf_mon_regs = unsafe { { let mut __init: cam_cdm_perf_mon_regs = core::mem::zeroed();
__init.perf_mon_ctrl = (((272 as i32)) as u32);
__init.perf_mon_0 = (((276 as i32)) as u32);
__init.perf_mon_1 = (((280 as i32)) as u32);
__init.perf_mon_2 = (((284 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg0: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((144 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg1: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((148 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg2: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((152 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg3: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((156 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg4: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((160 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg5: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((164 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg6: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((168 as i32)) as u32);
__init } };
    pub static mut cdm_1_0_scratch_reg7: cam_cdm_scratch_reg = unsafe { { let mut __init: cam_cdm_scratch_reg = core::mem::zeroed();
__init.scratch_reg = (((172 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_0_bl_fifo0: cam_cdm_bl_fifo_regs = unsafe { { let mut __init: cam_cdm_bl_fifo_regs = core::mem::zeroed();
__init.bl_fifo_base = (((80 as i32)) as u32);
__init.bl_fifo_len = (((84 as i32)) as u32);
__init.bl_fifo_store = (((88 as i32)) as u32);
__init.bl_fifo_cfg = (((92 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_0_irq0: cam_cdm_irq_regs = unsafe { { let mut __init: cam_cdm_irq_regs = core::mem::zeroed();
__init.irq_mask = (((48 as i32)) as u32);
__init.irq_clear = (((52 as i32)) as u32);
__init.irq_clear_cmd = (((56 as i32)) as u32);
__init.irq_set = (((60 as i32)) as u32);
__init.irq_set_cmd = (((64 as i32)) as u32);
__init.irq_status = (((68 as i32)) as u32);
__init } };
    pub static mut cdm_hw_1_0_cmn_reg_data: cam_cdm_common_reg_data = unsafe { { let mut __init: cam_cdm_common_reg_data = core::mem::zeroed();
__init.num_bl_fifo = (((1 as i32)) as u32);
__init.num_bl_fifo_irq = (((1 as i32)) as u32);
__init.num_bl_pending_req_reg = (((1 as i32)) as u32);
__init.num_scratch_reg = (((8 as i32)) as u32);
__init } };
    pub static msm_cam_hw_cdm_dt_match: [of_device_id; 12] = unsafe { { let mut __init: [of_device_id; 12] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 49u8;
__init[0].compatible[9] = 55u8;
__init[0].compatible[10] = 48u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 99u8;
__init[0].compatible[13] = 112u8;
__init[0].compatible[14] = 97u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 45u8;
__init[0].compatible[17] = 99u8;
__init[0].compatible[18] = 100u8;
__init[0].compatible[19] = 109u8;
__init[0].compatible[20] = 48u8;
__init[0].data = (((((&raw mut (cam_cdm_1_0_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 99u8;
__init[1].compatible[6] = 97u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 99u8;
__init[1].compatible[10] = 112u8;
__init[1].compatible[11] = 97u8;
__init[1].compatible[12] = 115u8;
__init[1].compatible[13] = 45u8;
__init[1].compatible[14] = 99u8;
__init[1].compatible[15] = 100u8;
__init[1].compatible[16] = 109u8;
__init[1].compatible[17] = 49u8;
__init[1].compatible[18] = 95u8;
__init[1].compatible[19] = 48u8;
__init[1].data = (((((&raw mut (cam_cdm_1_0_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 99u8;
__init[2].compatible[6] = 97u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 99u8;
__init[2].compatible[10] = 112u8;
__init[2].compatible[11] = 97u8;
__init[2].compatible[12] = 115u8;
__init[2].compatible[13] = 45u8;
__init[2].compatible[14] = 99u8;
__init[2].compatible[15] = 100u8;
__init[2].compatible[16] = 109u8;
__init[2].compatible[17] = 49u8;
__init[2].compatible[18] = 95u8;
__init[2].compatible[19] = 49u8;
__init[2].data = (((((&raw mut (cam_cdm_1_1_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 99u8;
__init[3].compatible[6] = 97u8;
__init[3].compatible[7] = 109u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 99u8;
__init[3].compatible[10] = 112u8;
__init[3].compatible[11] = 97u8;
__init[3].compatible[12] = 115u8;
__init[3].compatible[13] = 45u8;
__init[3].compatible[14] = 99u8;
__init[3].compatible[15] = 100u8;
__init[3].compatible[16] = 109u8;
__init[3].compatible[17] = 49u8;
__init[3].compatible[18] = 95u8;
__init[3].compatible[19] = 50u8;
__init[3].data = (((((&raw mut (cam_cdm_1_2_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 99u8;
__init[4].compatible[6] = 97u8;
__init[4].compatible[7] = 109u8;
__init[4].compatible[8] = 45u8;
__init[4].compatible[9] = 105u8;
__init[4].compatible[10] = 102u8;
__init[4].compatible[11] = 101u8;
__init[4].compatible[12] = 45u8;
__init[4].compatible[13] = 99u8;
__init[4].compatible[14] = 100u8;
__init[4].compatible[15] = 109u8;
__init[4].compatible[16] = 49u8;
__init[4].compatible[17] = 95u8;
__init[4].compatible[18] = 50u8;
__init[4].data = (((((&raw mut (cam_cdm_1_2_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 99u8;
__init[5].compatible[6] = 97u8;
__init[5].compatible[7] = 109u8;
__init[5].compatible[8] = 45u8;
__init[5].compatible[9] = 99u8;
__init[5].compatible[10] = 112u8;
__init[5].compatible[11] = 97u8;
__init[5].compatible[12] = 115u8;
__init[5].compatible[13] = 45u8;
__init[5].compatible[14] = 99u8;
__init[5].compatible[15] = 100u8;
__init[5].compatible[16] = 109u8;
__init[5].compatible[17] = 50u8;
__init[5].compatible[18] = 95u8;
__init[5].compatible[19] = 48u8;
__init[5].data = (((((&raw mut (cam_cdm_2_0_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 99u8;
__init[6].compatible[6] = 97u8;
__init[6].compatible[7] = 109u8;
__init[6].compatible[8] = 45u8;
__init[6].compatible[9] = 111u8;
__init[6].compatible[10] = 112u8;
__init[6].compatible[11] = 101u8;
__init[6].compatible[12] = 45u8;
__init[6].compatible[13] = 99u8;
__init[6].compatible[14] = 100u8;
__init[6].compatible[15] = 109u8;
__init[6].compatible[16] = 50u8;
__init[6].compatible[17] = 95u8;
__init[6].compatible[18] = 48u8;
__init[6].data = (((((&raw mut (cam_cdm_2_0_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 99u8;
__init[7].compatible[6] = 97u8;
__init[7].compatible[7] = 109u8;
__init[7].compatible[8] = 45u8;
__init[7].compatible[9] = 99u8;
__init[7].compatible[10] = 112u8;
__init[7].compatible[11] = 97u8;
__init[7].compatible[12] = 115u8;
__init[7].compatible[13] = 45u8;
__init[7].compatible[14] = 99u8;
__init[7].compatible[15] = 100u8;
__init[7].compatible[16] = 109u8;
__init[7].compatible[17] = 50u8;
__init[7].compatible[18] = 95u8;
__init[7].compatible[19] = 49u8;
__init[7].data = (((((&raw mut (cam_cdm_2_1_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[8].compatible[0] = 113u8;
__init[8].compatible[1] = 99u8;
__init[8].compatible[2] = 111u8;
__init[8].compatible[3] = 109u8;
__init[8].compatible[4] = 44u8;
__init[8].compatible[5] = 99u8;
__init[8].compatible[6] = 97u8;
__init[8].compatible[7] = 109u8;
__init[8].compatible[8] = 45u8;
__init[8].compatible[9] = 114u8;
__init[8].compatible[10] = 116u8;
__init[8].compatible[11] = 45u8;
__init[8].compatible[12] = 99u8;
__init[8].compatible[13] = 100u8;
__init[8].compatible[14] = 109u8;
__init[8].compatible[15] = 50u8;
__init[8].compatible[16] = 95u8;
__init[8].compatible[17] = 49u8;
__init[8].data = (((((&raw mut (cam_cdm_2_1_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[9].compatible[0] = 113u8;
__init[9].compatible[1] = 99u8;
__init[9].compatible[2] = 111u8;
__init[9].compatible[3] = 109u8;
__init[9].compatible[4] = 44u8;
__init[9].compatible[5] = 99u8;
__init[9].compatible[6] = 97u8;
__init[9].compatible[7] = 109u8;
__init[9].compatible[8] = 45u8;
__init[9].compatible[9] = 111u8;
__init[9].compatible[10] = 112u8;
__init[9].compatible[11] = 101u8;
__init[9].compatible[12] = 45u8;
__init[9].compatible[13] = 99u8;
__init[9].compatible[14] = 100u8;
__init[9].compatible[15] = 109u8;
__init[9].compatible[16] = 50u8;
__init[9].compatible[17] = 95u8;
__init[9].compatible[18] = 49u8;
__init[9].data = (((((&raw mut (cam_cdm_2_1_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init[10].compatible[0] = 113u8;
__init[10].compatible[1] = 99u8;
__init[10].compatible[2] = 111u8;
__init[10].compatible[3] = 109u8;
__init[10].compatible[4] = 44u8;
__init[10].compatible[5] = 99u8;
__init[10].compatible[6] = 97u8;
__init[10].compatible[7] = 109u8;
__init[10].compatible[8] = 45u8;
__init[10].compatible[9] = 114u8;
__init[10].compatible[10] = 116u8;
__init[10].compatible[11] = 45u8;
__init[10].compatible[12] = 99u8;
__init[10].compatible[13] = 100u8;
__init[10].compatible[14] = 109u8;
__init[10].compatible[15] = 50u8;
__init[10].compatible[16] = 95u8;
__init[10].compatible[17] = 50u8;
__init[10].data = (((((&raw mut (cam_cdm_2_2_reg_offset))) as *mut cam_cdm_hw_reg_offset)) as *const core::ffi::c_void);
__init } };
    pub static cam_hw_cdm_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_hw_cdm_component_bind);
__init.unbind = Some(cam_hw_cdm_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_hw_cdm_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_hw_cdm_probe);
__init.remove = Some(cam_hw_cdm_remove);
__init.driver.name = ((b"msm_cam_cdm\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_cam_hw_cdm_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
pub use __globals::cdm_hw_1_0_bl_pending_req0;
pub use __globals::cdm_hw_1_1_bl_pending_req0;
use __globals::cdm_hw_1_1_cmn_reg_offset;
use __globals::cdm_hw_1_1_titan_version;
use __globals::cdm_1_1_comp_wait_status0;
use __globals::cdm_1_1_comp_wait_status1;
use __globals::cdm_1_1_perf_mon0;
use __globals::cdm_1_1_scratch_reg0;
use __globals::cdm_1_1_scratch_reg1;
use __globals::cdm_1_1_scratch_reg2;
use __globals::cdm_1_1_scratch_reg3;
use __globals::cdm_1_1_scratch_reg4;
use __globals::cdm_1_1_scratch_reg5;
use __globals::cdm_1_1_scratch_reg6;
use __globals::cdm_1_1_scratch_reg7;
use __globals::cdm_hw_1_1_bl_fifo0;
use __globals::cdm_hw_1_1_irq0;
use __globals::cdm_hw_1_1_cmn_reg_data;
pub use __globals::cam_cdm_1_1_reg_offset;
pub use __globals::cdm_hw_1_2_bl_pending_req0;
use __globals::cdm_hw_1_2_cmn_reg_offset;
use __globals::cdm_hw_1_2_titan_version;
use __globals::cdm_1_2_comp_wait_status0;
use __globals::cdm_1_2_comp_wait_status1;
use __globals::cdm_1_2_perf_mon0;
use __globals::cdm_1_2_scratch_reg0;
use __globals::cdm_1_2_scratch_reg1;
use __globals::cdm_1_2_scratch_reg2;
use __globals::cdm_1_2_scratch_reg3;
use __globals::cdm_1_2_scratch_reg4;
use __globals::cdm_1_2_scratch_reg5;
use __globals::cdm_1_2_scratch_reg6;
use __globals::cdm_1_2_scratch_reg7;
use __globals::cdm_1_2_perf;
use __globals::cdm_1_2_icl;
use __globals::cdm_1_2_icl_data;
use __globals::cdm_hw_1_2_bl_fifo0;
use __globals::cdm_hw_1_2_irq0;
use __globals::cdm_hw_1_2_cmn_reg_data;
pub use __globals::cam_cdm_1_2_reg_offset;
pub use __globals::cdm_hw_2_0_bl_pending_req0;
pub use __globals::cdm_hw_2_0_bl_pending_req1;
use __globals::cdm_hw_2_0_cmn_reg_offset;
use __globals::cdm_2_0_comp_wait_status0;
use __globals::cdm_2_0_comp_wait_status1;
use __globals::cdm_2_0_perf_mon0;
use __globals::cdm_2_0_perf_mon1;
use __globals::cdm_2_0_scratch_reg0;
use __globals::cdm_2_0_scratch_reg1;
use __globals::cdm_2_0_scratch_reg2;
use __globals::cdm_2_0_scratch_reg3;
use __globals::cdm_2_0_scratch_reg4;
use __globals::cdm_2_0_scratch_reg5;
use __globals::cdm_2_0_scratch_reg6;
use __globals::cdm_2_0_scratch_reg7;
use __globals::cdm_2_0_scratch_reg8;
use __globals::cdm_2_0_scratch_reg9;
use __globals::cdm_2_0_scratch_reg10;
use __globals::cdm_2_0_scratch_reg11;
use __globals::cdm_2_0_icl;
use __globals::cdm_2_0_icl_data;
use __globals::cdm_2_0_icl_misc;
use __globals::cdm_hw_2_0_bl_fifo0;
use __globals::cdm_hw_2_0_bl_fifo1;
use __globals::cdm_hw_2_0_bl_fifo2;
use __globals::cdm_hw_2_0_bl_fifo3;
use __globals::cdm_hw_2_0_irq0;
use __globals::cdm_hw_2_0_irq1;
use __globals::cdm_hw_2_0_irq2;
use __globals::cdm_hw_2_0_irq3;
use __globals::cdm_hw_2_0_cmn_reg_data;
pub use __globals::cam_cdm_2_0_reg_offset;
pub use __globals::cdm_hw_2_1_bl_pending_req0;
pub use __globals::cdm_hw_2_1_bl_pending_req1;
use __globals::cdm_hw_2_1_cmn_reg_offset;
use __globals::cdm_2_1_comp_wait_status0;
use __globals::cdm_2_1_comp_wait_status1;
use __globals::cdm_2_1_perf_mon0;
use __globals::cdm_2_1_perf_mon1;
use __globals::cdm_2_1_scratch_reg0;
use __globals::cdm_2_1_scratch_reg1;
use __globals::cdm_2_1_scratch_reg2;
use __globals::cdm_2_1_scratch_reg3;
use __globals::cdm_2_1_scratch_reg4;
use __globals::cdm_2_1_scratch_reg5;
use __globals::cdm_2_1_scratch_reg6;
use __globals::cdm_2_1_scratch_reg7;
use __globals::cdm_2_1_scratch_reg8;
use __globals::cdm_2_1_scratch_reg9;
use __globals::cdm_2_1_scratch_reg10;
use __globals::cdm_2_1_scratch_reg11;
use __globals::cdm_2_1_icl;
use __globals::cdm_2_1_icl_data;
use __globals::cdm_2_1_icl_misc;
use __globals::cdm_hw_2_1_bl_fifo0;
use __globals::cdm_hw_2_1_bl_fifo1;
use __globals::cdm_hw_2_1_bl_fifo2;
use __globals::cdm_hw_2_1_bl_fifo3;
use __globals::cdm_hw_2_1_irq0;
use __globals::cdm_hw_2_1_irq1;
use __globals::cdm_hw_2_1_irq2;
use __globals::cdm_hw_2_1_irq3;
use __globals::cdm_hw_2_1_cmn_reg_data;
pub use __globals::cam_cdm_2_1_reg_offset;
pub use __globals::cdm_hw_2_2_bl_pending_req0;
pub use __globals::cdm_hw_2_2_bl_pending_req1;
use __globals::cdm_hw_2_2_cmn_reg_offset;
use __globals::cdm_2_2_comp_wait_status0;
use __globals::cdm_2_2_comp_wait_status1;
use __globals::cdm_2_2_perf_mon0;
use __globals::cdm_2_2_perf_mon1;
use __globals::cdm_2_2_scratch_reg0;
use __globals::cdm_2_2_scratch_reg1;
use __globals::cdm_2_2_scratch_reg2;
use __globals::cdm_2_2_scratch_reg3;
use __globals::cdm_2_2_scratch_reg4;
use __globals::cdm_2_2_scratch_reg5;
use __globals::cdm_2_2_scratch_reg6;
use __globals::cdm_2_2_scratch_reg7;
use __globals::cdm_2_2_scratch_reg8;
use __globals::cdm_2_2_scratch_reg9;
use __globals::cdm_2_2_scratch_reg10;
use __globals::cdm_2_2_scratch_reg11;
use __globals::cdm_2_2_icl;
use __globals::cdm_2_2_icl_data;
use __globals::cdm_2_2_icl_misc;
use __globals::cdm_hw_2_2_bl_fifo0;
use __globals::cdm_hw_2_2_bl_fifo1;
use __globals::cdm_hw_2_2_bl_fifo2;
use __globals::cdm_hw_2_2_bl_fifo3;
use __globals::cdm_hw_2_2_irq0;
use __globals::cdm_hw_2_2_irq1;
use __globals::cdm_hw_2_2_irq2;
use __globals::cdm_hw_2_2_irq3;
use __globals::cdm_hw_2_2_cmn_reg_data;
pub use __globals::cam_cdm_2_2_reg_offset;
use __globals::cam_cdm_1_0_reg_offset;
use __globals::cdm_hw_1_0_cmn_reg_offset;
use __globals::cdm_hw_1_0_titan_version;
use __globals::cdm_1_0_comp_wait_status0;
use __globals::cdm_1_0_comp_wait_status1;
use __globals::cdm_1_0_perf_mon0;
use __globals::cdm_1_0_scratch_reg0;
use __globals::cdm_1_0_scratch_reg1;
use __globals::cdm_1_0_scratch_reg2;
use __globals::cdm_1_0_scratch_reg3;
use __globals::cdm_1_0_scratch_reg4;
use __globals::cdm_1_0_scratch_reg5;
use __globals::cdm_1_0_scratch_reg6;
use __globals::cdm_1_0_scratch_reg7;
use __globals::cdm_hw_1_0_bl_fifo0;
use __globals::cdm_hw_1_0_irq0;
use __globals::cdm_hw_1_0_cmn_reg_data;
use __globals::msm_cam_hw_cdm_dt_match;
use __globals::cam_hw_cdm_component_ops;
pub use __globals::cam_hw_cdm_driver;

// source line 95
unsafe extern "C" fn cam_hw_cdm_get_id_by_name(mut name: *mut u8) -> u32 {
    if !(strnstr(((name) as *const u8), ((b"qcom,cam170-cpas-cdm0\0".as_ptr()) as *const u8), strlen(((b"qcom,cam170-cpas-cdm0\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-cpas-cdm1_0\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-cpas-cdm1_0\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-cpas-cdm1_1\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-cpas-cdm1_1\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-cpas-cdm1_2\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-cpas-cdm1_2\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-ife-cdm1_2\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-ife-cdm1_2\0".as_ptr()) as *const u8)))).is_null() {
        return (((3 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-cpas-cdm2_0\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-cpas-cdm2_0\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-ope-cdm2_0\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-ope-cdm2_0\0".as_ptr()) as *const u8)))).is_null() {
        return (((5 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-cpas-cdm2_1\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-cpas-cdm2_1\0".as_ptr()) as *const u8)))).is_null() {
        return (((2 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-rt-cdm2_1\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-rt-cdm2_1\0".as_ptr()) as *const u8)))).is_null() {
        return (((10 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-ope-cdm2_1\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-ope-cdm2_1\0".as_ptr()) as *const u8)))).is_null() {
        return (((5 as i32)) as u32);
    }
    if !(strnstr(((name) as *const u8), ((b"qcom,cam-rt-cdm2_2\0".as_ptr()) as *const u8), strlen(((b"qcom,cam-rt-cdm2_2\0".as_ptr()) as *const u8)))).is_null() {
        return (((10 as i32)) as u32);
    }
    return (((11 as i32)) as u32);
}

// source line 133
unsafe extern "C" fn cam_hw_cdm_enable_bl_done_irq(mut cdm_hw: *mut cam_hw_info, mut enable: bool, mut fifo_idx: u32) -> i32 {
    let mut rc: i32 = ((5 as i32)).wrapping_neg();
    let mut irq_mask: u32 = (0 as u32);
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((fifo_idx) as isize)))).irq_mask, (((&raw mut (irq_mask))) as *mut u32)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_enable_bl_done_irq\0".as_ptr()) as *const u8), (143 as i32), ((b"Failed to read CDM IRQ mask\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    if ((((enable) as i32)) == ((1 as i32))) {
        if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((fifo_idx) as isize)))).irq_mask, ((irq_mask) | ((((4 as i32)) as u32)))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_enable_bl_done_irq\0".as_ptr()) as *const u8), (151 as i32), ((b"Write failed to enable BL done irq\0".as_ptr()) as *const u8));
 };
        } else {
            set_bit(((fifo_idx) as i64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *mut u64));
            rc = (0 as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_enable_bl_done_irq\0".as_ptr()) as *const u8), (156 as i32), ((b"BL done irq enabled =%d\0".as_ptr()) as *const u8), ((generic_test_bit(((fifo_idx) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32));
 };
}
 };
        }
    } else {
        if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((fifo_idx) as isize)))).irq_mask, ((irq_mask) & ((((458755 as i32)) as u32)))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_enable_bl_done_irq\0".as_ptr()) as *const u8), (162 as i32), ((b"Write failed to disable BL done irq\0".as_ptr()) as *const u8));
 };
        } else {
            clear_bit(((fifo_idx) as i64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *mut u64));
            rc = (0 as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_enable_bl_done_irq\0".as_ptr()) as *const u8), (167 as i32), ((b"BL done irq disable =%d\0".as_ptr()) as *const u8), ((generic_test_bit(((fifo_idx) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32));
 };
}
 };
        }
    }
    return rc;
}

// source line 173
unsafe extern "C" fn cam_hw_cdm_pause_core(mut cdm_hw: *mut cam_hw_info, mut pause: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut val: u32 = (((1 as i32)) as u32);
    let mut core_en_reg: u32 = 0 as u32;
    let mut cdm_status_reg: u32 = 0 as u32;
    let mut pause_core_supported: bool = false;
    if pause {
        { let __old = val; let __nv = (__old | ((((2 as i32)) as u32))); val = __nv; __nv };
    }
    pause_core_supported = ((((((*((*((*(core)).offsets)).reg_data)).capabilities) as u64)) & ((1 as u64)))) != 0;
    if pause_core_supported {
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_en, (((&raw mut (core_en_reg))) as *mut u32));
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).cdm_status, (((&raw mut (cdm_status_reg))) as *mut u32));
        if (((((core_en_reg) & ((*((*((*(core)).offsets)).cmn_reg)).pause_core_enable_mask))) != 0) && ((!((((cdm_status_reg) & ((*((*((*(core)).offsets)).cmn_reg)).pause_core_done_mask))) != 0)))) {
            if (!(pause)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_pause_core\0".as_ptr()) as *const u8), (196 as i32), ((b"Pause core not done yet, can't resume core\0".as_ptr()) as *const u8));
 };
            }
            return ((11 as i32)).wrapping_neg();
        }
    }
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_en, val) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_pause_core\0".as_ptr()) as *const u8), (205 as i32), ((b"Failed to Write core_en for %s%u\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
        rc = ((5 as i32)).wrapping_neg();
    }
    if (((((pause) as i32)) != 0) && ((((pause_core_supported) as i32)) != 0)) {
        if (cam_common_read_poll_timeout((((((*((((&raw mut ((*(cdm_hw)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((*(core)).offsets)).cmn_reg)).cdm_status) as isize) as *mut core::ffi::c_void), (0 as u64), (((10000 as i32)) as u64), (*((*((*(core)).offsets)).cmn_reg)).pause_core_done_mask, (*((*((*(core)).offsets)).cmn_reg)).pause_core_done_mask, (((&raw mut (cdm_status_reg))) as *mut u32))) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_hw_cdm_pause_core\0".as_ptr()) as *const u8), (219 as i32), ((b"Pause core operation not successful: status=0x%08x\0".as_ptr()) as *const u8), cdm_status_reg);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_pause_core\0".as_ptr()) as *const u8), (221 as i32), ((b"Pause core CDM[%u] successful\0".as_ptr()) as *const u8), (*(core)).index);
 };
}
 };
        }
    }
    return rc;
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_enable_core_dbg(mut cdm_hw: *mut cam_hw_info, mut value: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_debug, value) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_enable_core_dbg\0".as_ptr()) as *const u8), (235 as i32), ((b"Failed to Write CDM HW core debug\0".as_ptr()) as *const u8));
 };
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_disable_core_dbg(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cdm_core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).core_debug, (0 as u32)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_disable_core_dbg\0".as_ptr()) as *const u8), (249 as i32), ((b"Failed to Write CDM HW core debug\0".as_ptr()) as *const u8));
 };
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_dump_scratch_registors(mut cdm_hw: *mut cam_hw_info) {
    let mut dump_reg: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_en, (((&raw mut (dump_reg))) as *mut u32));
    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_dump_scratch_registors\0".as_ptr()) as *const u8), (264 as i32), ((b"dump core en=%x\0".as_ptr()) as *const u8), dump_reg);
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_scratch_reg))) { break '__kf_loop_1; }
            cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).scratch)) as *const *const cam_cdm_scratch_reg)).wrapping_offset((i) as isize)))).scratch_reg, (((&raw mut (dump_reg))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_dump_scratch_registors\0".as_ptr()) as *const u8), (270 as i32), ((b"dump scratch%d=%x\0".as_ptr()) as *const u8), i, dump_reg);
 };
        }
    }
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo(mut cdm_hw: *mut cam_hw_info, mut fifo_idx: u32, mut pending_bl_req: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fifo_reg: u32 = 0 as u32;
    let mut fifo_id: u32 = 0 as u32;
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    '__lbl_end: {
        rc = (0 as i32);
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        if ((fifo_idx) >= ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo\0".as_ptr()) as *const u8), (288 as i32), ((b"BL_FIFO index is wrong. fifo_idx %d\0".as_ptr()) as *const u8), fifo_idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        fifo_reg = { let __a: u32 = fifo_idx; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        fifo_id = { let __a: u32 = fifo_idx; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if !((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).pending_req)) as *const *const cam_cdm_bl_pending_req_reg_params)).wrapping_offset((fifo_reg) as isize))).is_null() {
            if cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).pending_req)) as *const *const cam_cdm_bl_pending_req_reg_params)).wrapping_offset((fifo_reg) as isize)))).rb_offset, pending_bl_req) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo\0".as_ptr()) as *const u8), (301 as i32), ((b"Error reading CDM register\0".as_ptr()) as *const u8));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(pending_bl_req)) = (((((*(pending_bl_req))) >> (((((*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).pending_req)) as *const *const cam_cdm_bl_pending_req_reg_params)).wrapping_offset((fifo_reg) as isize)))).rb_next_fifo_shift).wrapping_mul(fifo_id))) as u32))) & ((*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).pending_req)) as *const *const cam_cdm_bl_pending_req_reg_params)).wrapping_offset((fifo_reg) as isize)))).rb_mask));
            rc = (0 as i32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo\0".as_ptr()) as *const u8), (315 as i32), ((b"Number of pending bl entries:%d in fifo: %d\0".as_ptr()) as *const u8), (*(pending_bl_req)), fifo_id);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 321
unsafe extern "C" fn cam_hw_cdm_dump_bl_fifo_data(mut cdm_hw: *mut cam_hw_info) {
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_pending_req: u32 = (0 as u32);
    let mut dump_reg: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo(cdm_hw, ((i) as u32), (((&raw mut (num_pending_req))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_bl_fifo_data\0".as_ptr()) as *const u8), (330 as i32), ((b"Fifo:%d content dump. num_pending_BLs: %d\0".as_ptr()) as *const u8), i, num_pending_req);
 };
            if (!((num_pending_req) != 0)) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth))) { break '__kf_loop_2; }
                    cam_cdm_write_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).bl_fifo_rb, ((j) as u32));
                    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).bl_fifo_base_rb, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
                    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).bl_fifo_len_rb, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_bl_fifo_data\0".as_ptr()) as *const u8), (348 as i32), ((b"BL_entry:%d base_addr:0x%x, len:%d, ARB:%d, tag:%d\0".as_ptr()) as *const u8), j, (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((1048575 as i32)) as u32))), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32)), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
 };
                }
            }
        }
    }
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_dump_core_debug_registers(mut cdm_hw: *mut cam_hw_info, mut pause_core: bool) {
    let mut dump_reg: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut core_dbg: u32 = (((65793 as i32)) as u32);
    let mut cdm_version: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut is_core_paused_already: bool = false;
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut inv_cmd_log: *const cam_cdm_icl_regs = (*((*((*(core)).offsets)).cmn_reg)).icl_reg;
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (368 as i32), ((b"Dumping debug data for %s%u\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
    if pause_core {
        cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).cdm_hw_version, (((&raw mut (cdm_version))) as *mut u32));
    if (((core_dbg) & ((((1 as i32)) as u32)))) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                { let __old = core_dbg; let __nv = (__old & ((((!((240 as i32)))) as u32))); core_dbg = __nv; __nv };
                { let __old = core_dbg; let __nv = (__old | (((((((i) << (((4 as i32)) as u32))) & ((240 as i32)))) as u32))); core_dbg = __nv; __nv };
                cam_hw_cdm_enable_core_dbg(cdm_hw, core_dbg);
                cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).debug_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
                { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (387 as i32), ((b"Core_dbg: 0x%x, Debug_status[%d]: 0x%x\0".as_ptr()) as *const u8), core_dbg, i, (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
            }
        }
        { let __old = core_dbg; let __nv = (__old & (((((-242i128) as i32)) as u32))); core_dbg = __nv; __nv };
        cam_hw_cdm_enable_core_dbg(cdm_hw, core_dbg);
    }
    if (((((core_dbg) & ((((256 as i32)) as u32)))) != 0) || ((((core_dbg) & ((((65536 as i32)) as u32)))) != 0)) {
        cam_hw_cdm_enable_core_dbg(cdm_hw, core_dbg);
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).debug_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (404 as i32), ((b"Debug_status: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_en, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).usr_data, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (412 as i32), ((b"Core_en: %u, Core_pause: %u User_data: 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((1 as i32)) as u32))), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((2 as i32)) as u32)))) != 0) as i32), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).current_used_ahb_base, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (422 as i32), ((b"Current AHB base address: 0x%x set by change base cmd by fifo: %u\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((805306368 as i32)) as u32)))) >> (((28 as i32)) as u32)));
 };
    } else {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (426 as i32), ((b"Current AHB base address: 0x%x set by change base cmd\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))));
 };
    }
    if (((core_dbg) & ((((256 as i32)) as u32)))) != 0 {
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).last_ahb_addr, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).last_ahb_data, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
        if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (442 as i32), ((b"Last AHB addr: 0x%x, data: 0x%x that cdm sent out from fifo: %u\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((805306368 as i32)) as u32)))) >> (((28 as i32)) as u32)));
 };
        } else {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (447 as i32), ((b"Last AHB addr: 0x%x, data: 0x%x that cdm sent out\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
        }
    } else {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (449 as i32), ((b"CDM HW AHB dump not enabled\0".as_ptr()) as *const u8));
 };
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).last_ahb_err_addr, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).last_ahb_err_data, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (464 as i32), ((b"Last Bad AHB addr: 0x%x and data: 0x%x from fifo: %u\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((805306368 as i32)) as u32)))) >> (((28 as i32)) as u32)));
 };
    } else {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (467 as i32), ((b"Last Bad AHB addr: 0x%x and data: 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32))), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
    }
    if !(inv_cmd_log).is_null() {
        if !((*(inv_cmd_log)).misc_regs).is_null() {
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).misc_regs)).icl_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (479 as i32), ((b"ICL_Status: last_invalid_fifo: %u, last known good fifo: %u\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((3 as i32)) as u32))), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((48 as i32)) as u32)))) >> (((4 as i32)) as u32)));
 };
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).misc_regs)).icl_inv_bl_addr, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (485 as i32), ((b"Last Inv Command BL's base_addr: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
        }
        if !((*(inv_cmd_log)).data_regs).is_null() {
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).data_regs)).icl_inv_data, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (492 as i32), ((b"First word of Last Inv cmd: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).data_regs)).icl_last_data_0, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).data_regs)).icl_last_data_1, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
            cam_cdm_read_hw_reg(cdm_hw, (*((*(inv_cmd_log)).data_regs)).icl_last_data_2, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (506 as i32), ((b"Last good cdm command's word[0]: 0x%x, word[1]: 0x%x, word[2]: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
        }
    }
    if (((core_dbg) & ((((65536 as i32)) as u32)))) != 0 {
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_en, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        is_core_paused_already = ((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((32 as i32)) as u32)))) != 0;
        if (!(is_core_paused_already)) {
            cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
        }
        cam_hw_cdm_dump_bl_fifo_data(cdm_hw);
        if (!(is_core_paused_already)) {
            cam_hw_cdm_pause_core(cdm_hw, ((0 as i32)) != 0);
        }
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_cfg, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (539 as i32), ((b"Core cfg: AHB_Burst_Len: %u, AHB_Burst_En: %u, AHB_stop_on_err: %u, Priority: %s, Imp_Wait: %u, Pririty_mask: 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((15 as i32)) as u32))), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16 as i32)) as u32)))) != 0) as i32), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((256 as i32)) as u32)))) != 0) as i32), (if ((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((65536 as i32)) as u32)))) != 0 { ((b"RR\0".as_ptr()) as *mut u8) } else { ((b"PRI\0".as_ptr()) as *mut u8) }), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((131072 as i32)) as u32)))) != 0) as i32), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32)));
 };
    } else {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (547 as i32), ((b"Core cfg: AHB_Burst_Len: %u, AHB_Burst_En: %u, AHB_stop_on_err: %u\0".as_ptr()) as *const u8), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((15 as i32)) as u32))), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((16 as i32)) as u32)))) != 0) as i32), ((((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((256 as i32)) as u32)))) != 0) as i32));
 };
    }
    if ((cdm_version) >= ((((536936448 as i32)) as u32))) {
        cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).irq_context_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (553 as i32), ((b"irq_context_status: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo_irq))) { break '__kf_loop_2; }
            cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_set, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
            cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_mask, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
            cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_clear, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32));
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (568 as i32), ((b"cnt %d irq status 0x%x set 0x%x mask 0x%x clear 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
 };
        }
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).current_bl_base, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).current_bl_len, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (586 as i32), ((b"Last fetched BL by cdm from fifo: %u has Base: 0x%x, len: %d ARB: %d tag: %d \0".as_ptr()) as *const u8), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((12582912 as i32)) as u32)))) >> (((22 as i32)) as u32)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((1048575 as i32)) as u32))), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32)), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
 };
    } else {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (593 as i32), ((b"Last fetched BL by cdm has Base: 0x%x, len: %d tag: %d \0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((((1048575 as i32)) as u32))), (((((*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
 };
    }
    cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).wait_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).comp_wait)) as *const *const cam_cdm_comp_wait_status)).wrapping_offset(((0 as i32)) as isize)))).comp_wait_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw const (*((*((*(core)).offsets)).cmn_reg)).comp_wait)) as *const *const cam_cdm_comp_wait_status)).wrapping_offset(((1 as i32)) as isize)))).comp_wait_status, (((((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_dump_core_debug_registers\0".as_ptr()) as *const u8), (604 as i32), ((b"Wait status: 0x%x, Comp_wait_status0: 0x%x:, Comp_wait_status1: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (dump_reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
    cam_hw_cdm_disable_core_dbg(cdm_hw);
    if pause_core {
        cam_hw_cdm_pause_core(cdm_hw, ((0 as i32)) != 0);
    }
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_arbitration_type(mut cdm_version: u32, mut id: u32) -> u32 {
    let mut arbitration: u32 = 0 as u32;
    '__lbl_end: {
        if ((cdm_version) < ((((536870912 as i32)) as u32))) {
            arbitration = (0 as u32);
            break '__lbl_end;
        }
        match ((id) as i128) {
            2 => '__kf_sw_1: {
                arbitration = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                arbitration = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
        }
    } // label: end
    return arbitration;
    0 as u32
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_set_cdm_blfifo_cfg(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    '__lbl_end: {
        rc = (0 as i32);
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo_irq))) { break '__kf_loop_1; }
                if (!((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth) != 0)) {
                    continue '__kf_loop_1;
                }
                rc = ((cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_mask, (((458755 as i32)) as u32))) as i32);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_set_cdm_blfifo_cfg\0".as_ptr()) as *const u8), (648 as i32), ((b"Unable to write to %s%u irq mask register\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
        if (((*(core)).hw_version) >= ((((536870912 as i32)) as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
                    rc = ((cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(core)).offsets)).bl_fifo_reg)) as *mut *const cam_cdm_bl_fifo_regs)).wrapping_offset((i) as isize)))).bl_fifo_cfg, ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth) << (((16 as i32)) as u32)))) as i32);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_set_cdm_blfifo_cfg\0".as_ptr()) as *const u8), (664 as i32), ((b"Unable to write to %s%u irq mask register\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_set_cdm_core_cfg(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut cdm_version: u32 = 0 as u32;
    let mut cfg_mask: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut pvt_data: *mut cam_cdm_private_dt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
    '__lbl_end: {
        cfg_mask = (0 as u32);
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        pvt_data = ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data);
        cfg_mask = ((((((((((cfg_mask) as u64)) | ((256 as u64)))) | ((16 as u64)))) | ((15 as u64)))) as u32);
        if cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).cdm_hw_version, (((&raw mut (cdm_version))) as *mut u32)) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_set_cdm_core_cfg\0".as_ptr()) as *const u8), (694 as i32), ((b"Error reading %s%u register\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((cdm_version) >= ((((536870912 as i32)) as u32))) {
            if (((((*(core)).id) != ((((2 as i32)) as u32)))) && ((!((*(pvt_data)).is_single_ctx_cdm)))) {
                cfg_mask = ((((((cfg_mask) as u64)) | ((131072 as u64)))) as u32);
            }
            if (((*(core)).arbitration) == ((((1 as i32)) as u32))) {
                cfg_mask = ((((((cfg_mask) as u64)) | ((65536 as u64)))) as u32);
            }
        }
        if ((cdm_version) >= ((((536936448 as i32)) as u32))) {
            cfg_mask = ((cfg_mask) | ((((((*(pvt_data)).priority_group) as u32)) << (((*((*((*(core)).offsets)).cmn_reg)).priority_group_bit_offset) as u32))));
        }
        rc = ((cam_cdm_write_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).core_cfg, cfg_mask)) as i32);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_set_cdm_core_cfg\0".as_ptr()) as *const u8), (719 as i32), ((b"Error writing %s%u core cfg\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_wait_for_bl_fifo(mut cdm_hw: *mut cam_hw_info, mut bl_count: u32, mut fifo_idx: u32) -> i32 {
    let mut pending_bl: u32 = 0 as u32;
    let mut available_bl_slots: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut time_left: i64 = 0 as i64;
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut bl_fifo: *mut cam_cdm_bl_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_fifo);
    '__lbl_end: {
        pending_bl = (0 as u32);
        available_bl_slots = (0 as i32);
        rc = ((5 as i32)).wrapping_neg();
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        bl_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_fifo);
        if ((fifo_idx) >= ((((4 as i32)) as u32))) {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (744 as i32), ((b"Invalid fifo index %d rc = %d\0".as_ptr()) as *const u8), fifo_idx, rc);
 };
            break '__lbl_end;
        }
        bl_fifo = (((((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))) as *mut cam_cdm_bl_fifo);
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if (cam_hw_cdm_bl_fifo_pending_bl_rb_in_fifo(cdm_hw, fifo_idx, (((&raw mut (pending_bl))) as *mut u32))) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (752 as i32), ((b"Failed to read CDM pending BL's\0".as_ptr()) as *const u8));
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                available_bl_slots = (((((*(bl_fifo)).bl_depth).wrapping_sub(pending_bl))) as i32);
                if ((available_bl_slots) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (760 as i32), ((b"Invalid available slots %d:%d:%d\0".as_ptr()) as *const u8), available_bl_slots, (*(bl_fifo)).bl_depth, pending_bl);
 };
                    break '__kf_loop_1;
                }
                if (((0 as i32)) == (((available_bl_slots).wrapping_sub((1 as i32))))) {
                    reinit_completion((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_complete)) as *mut completion));
                    rc = cam_hw_cdm_enable_bl_done_irq(cdm_hw, ((1 as i32)) != 0, fifo_idx);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (769 as i32), ((b"Enable BL done irq failed\0".as_ptr()) as *const u8));
 };
                        break '__kf_loop_1;
                    }
                    time_left = ((cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_complete)) as *mut completion), msecs_to_jiffies((((2000 as i32)) as u32)))) as i64);
                    if ((time_left) <= ((0 as i64))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (778 as i32), ((b"CDM HW BL Wait timed out failed\0".as_ptr()) as *const u8));
 };
                        if (cam_hw_cdm_enable_bl_done_irq(cdm_hw, ((0 as i32)) != 0, fifo_idx)) != 0 {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (782 as i32), ((b"Disable BL done irq failed\0".as_ptr()) as *const u8));
 };
                        }
                        rc = ((5 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    if (cam_hw_cdm_enable_bl_done_irq(cdm_hw, ((0 as i32)) != 0, fifo_idx)) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (788 as i32), ((b"Disable BL done irq failed\0".as_ptr()) as *const u8));
 };
                    }
                    rc = (1 as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (790 as i32), ((b"CDM HW is ready for data\0".as_ptr()) as *const u8));
 };
}
 };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_wait_for_bl_fifo\0".as_ptr()) as *const u8), (794 as i32), ((b"BL slot available_cnt=%d requested=%d\0".as_ptr()) as *const u8), ((available_bl_slots).wrapping_sub((1 as i32))), bl_count);
 };
}
 };
                    rc = ((available_bl_slots).wrapping_sub((1 as i32)));
                    break '__kf_loop_1;
                }
            }
            if !(((1 as i32)) != 0) { break '__kf_loop_1; }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_bl_write(mut cdm_hw: *mut cam_hw_info, mut src: u32, mut len: u32, mut tag: u32, mut set_arb: bool, mut fifo_idx: u32) -> bool {
    let mut cdm_core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_bl_write\0".as_ptr()) as *const u8), (814 as i32), ((b"%s%d Base: 0x%x, Len: %u, Tag: %u, set_arb: %u, fifo_idx: %u\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index, src, len, tag, ((set_arb) as i32), fifo_idx);
 };
}
 };
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).bl_fifo_reg)) as *mut *const cam_cdm_bl_fifo_regs)).wrapping_offset((fifo_idx) as isize)))).bl_fifo_base, src) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_bl_write\0".as_ptr()) as *const u8), (819 as i32), ((b"Failed to write CDM base to BL base\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)) != 0;
    }
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).bl_fifo_reg)) as *mut *const cam_cdm_bl_fifo_regs)).wrapping_offset((fifo_idx) as isize)))).bl_fifo_len, ((((((len) & ((((1048575 as i32)) as u32)))) | (((((tag) & ((((255 as i32)) as u32)))) << (((24 as i32)) as u32))))) | ((((if (((set_arb) as i32)) != 0 { (1048576 as i32) } else { (0 as i32) })) as u32)))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_bl_write\0".as_ptr()) as *const u8), (827 as i32), ((b"Failed to write CDM BL len\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_commit_bl_write(mut cdm_hw: *mut cam_hw_info, mut fifo_idx: u32) -> bool {
    let mut cdm_core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).bl_fifo_reg)) as *mut *const cam_cdm_bl_fifo_regs)).wrapping_offset((fifo_idx) as isize)))).bl_fifo_store, (((1 as i32)) as u32)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_commit_bl_write\0".as_ptr()) as *const u8), (840 as i32), ((b"Failed to write CDM commit BL\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_submit_gen_irq(mut cdm_hw: *mut cam_hw_info, mut req: *mut cam_cdm_hw_intf_cmd_submit_bl, mut fifo_idx: u32) -> i32 {
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut cdm_cmd: *mut cam_cdm_bl_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    let mut hw_vaddr_ptr: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut bit_wr_enable: bool = false;
    let mut fast_callback_enabled: bool = false;
    let mut len: u64 = 0 as u64;
    let mut genirq_cmd_size: u64 = 0 as u64;
    let mut bl_tag: u8 = 0 as u8;
    let mut flags: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_node: {
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        cdm_cmd = (*(req)).data;
        hw_vaddr_ptr = (0 as u64);
        bit_wr_enable = (((*((*((*(core)).offsets)).reg_data)).num_bl_fifo) > ((((1 as i32)) as u32)));
        fast_callback_enabled = ((0 as i32)) != 0;
        bl_tag = ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag;
        if ((((bl_tag) as u32)) > (((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_depth).wrapping_sub((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (864 as i32), ((b"Invalid BL Tag: %u, BL Depth: %d, Fifo_idx: %d\0".as_ptr()) as *const u8), ((bl_tag) as i32), ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_depth, fifo_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        genirq_cmd_size = (((((((4 as i32)) as u32)).wrapping_mul((((*((*(core)).ops)).cdm_required_size_genirq).unwrap_unchecked())()))) as u64);
        rc = cam_mem_get_io_buf((*((*(cdm_cmd)).genirq_buff)).handle, ((*(core)).iommu_hdl).non_secure, (((&raw mut (hw_vaddr_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (873 as i32), ((b"Getting a hwva from mem_hdl failed. rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fast_complete_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((!((*(cdm_cmd)).fast_complete).is_null()) && (((((bl_tag) as i32)) < ((64 as i32))))) {
            (*((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((bl_tag) as isize)) = (*(cdm_cmd)).fast_complete;
            fast_callback_enabled = ((1 as i32)) != 0;
        }
        spin_unlock_irqrestore((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fast_complete_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (891 as i32), ((b"Last Tag: %u, Total BLs: %d, Cookie: %d, Fast callback enabled: %s\0".as_ptr()) as *const u8), ((bl_tag) as i32), (*(cdm_cmd)).cmd_arrary_count, (*(cdm_cmd)).cookie, (if (((fast_callback_enabled) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
        node = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((56u64), (3264 as u32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (893 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cdm_bl_cb_request_entry);
        if (!(!(node).is_null())) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (895 as i32), ((b"Failed while getting memory for the Node\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(node)).request_type = (((1 as i32)) as u32);
        (*(node)).client_hdl = (*(req)).handle;
        (*(node)).cookie = (((*(cdm_cmd)).cookie) as u32);
        (*(node)).bl_tag = bl_tag;
        (*(node)).userdata = (*(cdm_cmd)).userdata;
        (*(node)).fast_callback_enabled = fast_callback_enabled;
        list_add_tail((((&raw mut (*(node)).entry)) as *mut list_head), (((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_request_list)) as *mut list_head));
        (((*((*(core)).ops)).cdm_write_genirq).unwrap_unchecked())(((*((*(cdm_cmd)).genirq_buff)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(cdm_cmd)).genirq_buff)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), ((bl_tag) as u32), bit_wr_enable, fifo_idx);
        rc = ((cam_hw_cdm_bl_write(cdm_hw, ((((hw_vaddr_ptr).wrapping_add((((*((*(cdm_cmd)).genirq_buff)).offset) as u64)))) as u32), ((((genirq_cmd_size).wrapping_sub((((1 as i32)) as u64)))) as u32), ((bl_tag) as u32), (*(cdm_cmd)).gen_irq_arb, fifo_idx)) as i32);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (913 as i32), ((b"CDM hw bl write failed for gen irq bl_tag = %u\0".as_ptr()) as *const u8), ((bl_tag) as i32));
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_free_node;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (920 as i32), ((b"GenIRQ BL: First Word: 0x%llx Second Word: 0x%llx\0".as_ptr()) as *const u8), (*(((*((*(cdm_cmd)).genirq_buff)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(cdm_cmd)).genirq_buff)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))), (*((((*((*(cdm_cmd)).genirq_buff)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(cdm_cmd)).genirq_buff)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(((1 as i32)) as isize))));
 };
}
 };
        { let __lp = ((&raw mut (*((*(cdm_cmd)).genirq_buff)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((genirq_cmd_size) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(cdm_cmd)).genirq_buff)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((genirq_cmd_size) as u32)); *__lp = __nv; __nv };
        if cam_presil_mode_enabled() {
            { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (928 as i32), ((b"Sending CDM gen irq cmd buffer:%d with iommu_hdl:%d\0".as_ptr()) as *const u8), (*((*(cdm_cmd)).genirq_buff)).handle, ((*(core)).iommu_hdl).non_secure);
 };
}
 };
            rc = cam_mem_mgr_send_buffer_to_presil(((*(core)).iommu_hdl).non_secure, (*((*(cdm_cmd)).genirq_buff)).handle);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (935 as i32), ((b"Failed to send CDM gen irq cmd buffer fifo_idx:%d mem_handle:%d rc:%d\0".as_ptr()) as *const u8), fifo_idx, (*((*(cdm_cmd)).genirq_buff)).handle, rc);
 };
                break '__lbl_free_node;
            }
        }
        if cam_hw_cdm_commit_bl_write(cdm_hw, fifo_idx) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_gen_irq\0".as_ptr()) as *const u8), (943 as i32), ((b"Cannot commit the genirq BL with Tag: %u\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_free_node;
        }
        trace_cam_log_event(((b"CDM_START\0".as_ptr()) as *const u8), ((b"CDM_START_IRQ\0".as_ptr()) as *const u8), (*(cdm_cmd)).cookie, (0 as u64));
        return rc;
    } // label: free_node
    list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_submit_debug_gen_irq(mut cdm_hw: *mut cam_hw_info, mut req: *mut cam_cdm_hw_intf_cmd_submit_bl, mut fifo_idx: u32) -> i32 {
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut cdm_cmd: *mut cam_cdm_bl_request = (*(req)).data;
    let mut hw_vaddr_ptr: u64 = (0 as u64);
    let mut rc: i32 = 0 as i32;
    let mut bit_wr_enable: bool = ((0 as i32)) != 0;
    let mut len: u64 = 0 as u64;
    let mut genirq_cmd_size: u64 = 0 as u64;
    genirq_cmd_size = (((((((4 as i32)) as u32)).wrapping_mul((((*((*(core)).ops)).cdm_required_size_genirq).unwrap_unchecked())()))) as u64);
    if ((((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as u32)) > (((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_depth).wrapping_sub((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (976 as i32), ((b"Invalid BL Tag: %d, BL Depth: %d Fifo_idx: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32), ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_depth, fifo_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*((*(cdm_cmd)).genirq_buff)).size).wrapping_sub((*((*(cdm_cmd)).genirq_buff)).used_bytes))) as u64)) < (genirq_cmd_size)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (981 as i32), ((b"Insufficient memory for GenIRQ Command\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (986 as i32), ((b"Last Tag: 0x%x Total BLs: %d, Cookie: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32), (*(cdm_cmd)).cmd_arrary_count, (*(cdm_cmd)).cookie);
 };
}
 };
    rc = cam_mem_get_io_buf((*((*(cdm_cmd)).genirq_buff)).handle, ((*(core)).iommu_hdl).non_secure, (((&raw mut (hw_vaddr_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (991 as i32), ((b"Getting a hwva from mem_hdl failed. rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*((*(core)).offsets)).reg_data)).num_bl_fifo) > ((((1 as i32)) as u32))) {
        bit_wr_enable = ((1 as i32)) != 0;
    }
    (((*((*(core)).ops)).cdm_write_genirq).unwrap_unchecked())(((*((*(cdm_cmd)).genirq_buff)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(cdm_cmd)).genirq_buff)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize), (((255 as i32)) as u32), bit_wr_enable, fifo_idx);
    rc = ((cam_hw_cdm_bl_write(cdm_hw, ((((hw_vaddr_ptr).wrapping_add((((*((*(cdm_cmd)).genirq_buff)).offset) as u64)))) as u32), ((((genirq_cmd_size).wrapping_sub((((1 as i32)) as u64)))) as u32), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as u32), ((0 as i32)) != 0, fifo_idx)) as i32);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (1008 as i32), ((b"CDM hw bl write failed for Debug GenIRQ USRdata: %d, Tag: 0x%x\0".as_ptr()) as *const u8), (255 as i32), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
        return ((5 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*((*(cdm_cmd)).genirq_buff)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((genirq_cmd_size) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(cdm_cmd)).genirq_buff)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((genirq_cmd_size) as u32)); *__lp = __nv; __nv };
    if cam_hw_cdm_commit_bl_write(cdm_hw, fifo_idx) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_debug_gen_irq\0".as_ptr()) as *const u8), (1017 as i32), ((b"Cannot commit the Debug GenIRQ BL with Tag: 0x%x\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
        return ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_submit_bl(mut cdm_hw: *mut cam_hw_info, mut req: *mut cam_cdm_hw_intf_cmd_submit_bl, mut client: *mut cam_cdm_client) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut cdm_cmd: *mut cam_cdm_bl_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut bl_fifo: *mut cam_cdm_bl_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_fifo);
    let mut fifo_idx: u32 = 0 as u32;
    let mut write_count: i32 = 0 as i32;
    let mut hw_vaddr_ptr: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        cdm_cmd = (*(req)).data;
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        bl_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_fifo);
        fifo_idx = (0 as u32);
        write_count = (0 as i32);
        fifo_idx = (((((*(client)).handle) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)));
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1039 as i32), ((b"Submit bl to %s%u\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
}
 };
        if ((fifo_idx) >= ((((4 as i32)) as u32))) {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1043 as i32), ((b"Invalid handle 0x%x, rc = %d\0".as_ptr()) as *const u8), (*(client)).handle, rc);
 };
            break '__lbl_end;
        }
        if (((((*((*(cdm_cmd)).genirq_buff)).size).wrapping_sub((*((*(cdm_cmd)).genirq_buff)).used_bytes))) < ((((((*((*(core)).ops)).cdm_required_size_genirq).unwrap_unchecked())()).wrapping_mul((((4 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1049 as i32), ((b"Insufficient memory for GenIRQ Command\0".as_ptr()) as *const u8));
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        bl_fifo = (((((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))) as *mut cam_cdm_bl_fifo);
        if (((*((*(req)).data)).cmd_arrary_count) > ((*(bl_fifo)).bl_depth)) {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1060 as i32), ((b"requested BL more than max size, cnt=%d max=%d\0".as_ptr()) as *const u8), (*((*(req)).data)).cmd_arrary_count, (*(bl_fifo)).bl_depth);
 };
        }
        mutex_lock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fifo_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
        if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
            mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fifo_lock)) as *mut mutex));
            return ((11 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((*(req)).data)).cmd_arrary_count))) { break '__kf_loop_1; }
                hw_vaddr_ptr = (0 as u64);
                len = (0 as u64);
                if (((!((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) != 0))) || (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) > ((((1048576 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1086 as i32), ((b"cmd len=: %d is invalid_ent: %d, num_cmd_ent: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len, i, (*((*(req)).data)).cmd_arrary_count);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1101 as i32), ((b"In error/reset/PF state cnt=%d total cnt=%d cdm_status 0x%x\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count, (*(core)).cdm_status);
 };
 };
                    rc = ((11 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                if ((write_count) == ((0 as i32))) {
                    write_count = cam_hw_cdm_wait_for_bl_fifo(cdm_hw, (((*((*(req)).data)).cmd_arrary_count).wrapping_sub(i)), fifo_idx);
                    if ((write_count) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1110 as i32), ((b"wait for bl fifo failed for ent: %u\0".as_ptr()) as *const u8), i);
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                }
                if (((*((*(req)).data)).r#type) == ((0 as u32))) {
                    rc = cam_mem_get_io_buf((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle, ((*(core)).iommu_hdl).non_secure, (((&raw mut (hw_vaddr_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1123 as i32), ((b"Getting a hwva from mem_hdl failed. rc: %d, cmd_ent: %u\0".as_ptr()) as *const u8), rc, i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                } else {
                    if (((*((*(req)).data)).r#type) == ((((1 as i32)) as u32))) {
                        if (!(!((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).hw_iova).is_null())) {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1129 as i32), ((b"hw_iova is null for ent: %d\0".as_ptr()) as *const u8), i);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_1;
                        }
                        hw_vaddr_ptr = (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).hw_iova) as u64);
                        len = ((((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len).wrapping_add(((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset))) as u64);
                    } else {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1139 as i32), ((b"Only mem hdl/hw va type is supported %d\0".as_ptr()) as *const u8), (*((*(req)).data)).r#type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                }
                if (((((hw_vaddr_ptr) != 0) && ((len) != 0))) && (((len) >= (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset) as u64))))) {
                    if ((((len).wrapping_sub(((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset) as u64)))) < (((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len) as u64))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1149 as i32), ((b"Not enough buffer cmd offset: %u cmd length: %u\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1155 as i32), ((b"Got the hwva: %pK, type: %u\0".as_ptr()) as *const u8), hw_vaddr_ptr, (*((*(req)).data)).r#type);
 };
}
 };
                    rc = ((cam_hw_cdm_bl_write(cdm_hw, ((((hw_vaddr_ptr) as u32)).wrapping_add(((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset)), ((((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).len).wrapping_sub((((1 as i32)) as u32))), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as u32), ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).arbitrate, fifo_idx)) as i32);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1165 as i32), ((b"Hw bl write failed %d:%d\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count);
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    if cam_hw_cdm_commit_bl_write(cdm_hw, fifo_idx) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1172 as i32), ((b"Commit failed for BL: %d Tag: %u\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__kf_loop_1;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1179 as i32), ((b"Commit success for BL: %d of %d, Tag: %u\0".as_ptr()) as *const u8), ((i).wrapping_add((((1 as i32)) as u32))), (*((*(req)).data)).cmd_arrary_count, ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
}
 };
                    { let __old = write_count; let __nv = (__old).wrapping_sub(1); write_count = __nv; __old };
                    { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = { let __b: u8 = (((((*(bl_fifo)).bl_depth).wrapping_sub((((1 as i32)) as u32)))) as u8); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
                    if ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).enable_debug_gen_irq {
                        if ((write_count) == ((0 as i32))) {
                            write_count = cam_hw_cdm_wait_for_bl_fifo(cdm_hw, (((1 as i32)) as u32), fifo_idx);
                            if ((write_count) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1191 as i32), ((b"wait for bl fifo failed %d:%d\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count);
 };
                                rc = ((5 as i32)).wrapping_neg();
                                break '__kf_loop_1;
                            }
                        }
                        rc = cam_hw_cdm_submit_debug_gen_irq(cdm_hw, req, fifo_idx);
                        if (!((rc) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1201 as i32), ((b"Commit success for Dbg_GenIRQ_BL, Tag: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
}
 };
                            { let __old = write_count; let __nv = (__old).wrapping_sub(1); write_count = __nv; __old };
                            { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = { let __b: u8 = (((((*(bl_fifo)).bl_depth).wrapping_sub((((1 as i32)) as u32)))) as u8); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
                        } else {
                            { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1208 as i32), ((b"Failed in submitting the debug gen entry. rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            continue '__kf_loop_1;
                        }
                    }
                    if ((((((*((*(req)).data)).flag) as i32)) != 0) && (((i) == ((((*((*(req)).data)).cmd_arrary_count).wrapping_sub((((1 as i32)) as u32))))))) {
                        if ((write_count) == ((0 as i32))) {
                            write_count = cam_hw_cdm_wait_for_bl_fifo(cdm_hw, (((1 as i32)) as u32), fifo_idx);
                            if ((write_count) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1220 as i32), ((b"wait for bl fifo failed %d:%d\0".as_ptr()) as *const u8), i, (*((*(req)).data)).cmd_arrary_count);
 };
                                rc = ((5 as i32)).wrapping_neg();
                                break '__kf_loop_1;
                            }
                        }
                        if (((*(core)).arbitration) == ((((2 as i32)) as u32))) {
                            (*(cdm_cmd)).gen_irq_arb = ((1 as i32)) != 0;
                        } else {
                            (*(cdm_cmd)).gen_irq_arb = ((0 as i32)) != 0;
                        }
                        rc = cam_hw_cdm_submit_gen_irq(cdm_hw, req, fifo_idx);
                        if (!((rc) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1234 as i32), ((b"Commit success for GenIRQ_BL, Tag: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag) as i32));
 };
}
 };
                            { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_tag)) as *mut u8; let __old = *__lp; let __nv = { let __b: u8 = (((((*(bl_fifo)).bl_depth).wrapping_sub((((1 as i32)) as u32)))) as u8); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
                        }
                    } else {
                        if (((!((*((*(req)).data)).flag))) && (((i) == ((((*((*(req)).data)).cmd_arrary_count).wrapping_sub((((1 as i32)) as u32))))))) {
                            ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).last_bl_tag_done = ((((1 as i32)).wrapping_neg()) as u8);
                        }
                    }
                } else {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_submit_bl\0".as_ptr()) as *const u8), (1245 as i32), ((b"Sanity check failed for cdm_cmd: %d, Hdl: 0x%x, len: %zu, offset: 0x%x, num_cmds: %d\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).bl_addr).mem_handle, len, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset((i) as isize))).offset, (*((*(req)).data)).cmd_arrary_count);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
        mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fifo_lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 1258
unsafe extern "C" fn cam_hw_cdm_reset_cleanup(mut cdm_hw: *mut cam_hw_info, mut handle: u32) {
    let mut core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut tnode: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut flush_hw: bool = ((0 as i32)) != 0;
    let mut reset_err: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        flush_hw = ((1 as i32)) != 0;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        reset_err = ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            {
                { { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_request_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(node)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_cdm_bl_cb_request_entry = tnode; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(tnode)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(node)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_request_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((*(node)).request_type) == ((((1 as i32)) as u32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_reset_cleanup\0".as_ptr()) as *const u8), (1283 as i32), ((b"Notifying client %d for tag %d\0".as_ptr()) as *const u8), (*(node)).client_hdl, (((*(node)).bl_tag) as i32));
 };
}
 };
                        if flush_hw {
                            let mut status: u32 = (((if (((reset_err) as i32)) != 0 { (7 as i32) } else { (6 as i32) })) as u32);
                            cam_cdm_notify_clients(cdm_hw, (if (((*(node)).client_hdl) == (handle)) { (((5 as i32)) as u32) } else { status }), ((node) as *mut core::ffi::c_void));
                        } else {
                            cam_cdm_notify_clients(cdm_hw, (((4 as i32)) as u32), ((node) as *mut core::ffi::c_void));
                        }
                    }
                    list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
                    node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
                }
            }
            ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_tag = (0 as u8);
            ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).last_bl_tag_done = ((((1 as i32)).wrapping_neg()) as u8);
            atomic_set((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_record)) as *mut atomic_t), (0 as i32));
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_3; }
                    (*((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
                }
            }
            spin_unlock_irqrestore((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock), flags);
        }
    }
}

// source line 1318
unsafe extern "C" fn cam_hw_cdm_work(mut work: *mut work_struct) {
    let mut payload: *mut cam_cdm_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut i: i32 = 0 as i32;
    let mut fifo_idx: i32 = 0 as i32;
    let mut tnode: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    payload = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_work_payload) };
    if (!(!(payload).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1329 as i32), ((b"NULL payload\0".as_ptr()) as *const u8));
 };
        return;
    }
    cdm_hw = (*(payload)).hw;
    core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    fifo_idx = (*(payload)).fifo_idx;
    if ((((((fifo_idx) as u32)) >= ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) || ((!((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_depth) != 0)))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1339 as i32), ((b"Invalid fifo idx %d\0".as_ptr()) as *const u8), fifo_idx);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
        payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
        return;
    }
    cam_common_util_thread_switch_delay_detect(((b"cam_cdm_workq\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), ((cam_hw_cdm_work as *const ()) as *mut core::ffi::c_void), (*(payload)).workq_scheduled_ts, (((5 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1350 as i32), ((b"IRQ status=0x%x\0".as_ptr()) as *const u8), (*(payload)).irq_status);
 };
}
 };
    if ((((*(payload)).irq_status) & ((((2 as i32)) as u32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1354 as i32), ((b"inline IRQ data=0x%x last tag: 0x%x\0".as_ptr()) as *const u8), (*(payload)).irq_data, ((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset(((*(payload)).fifo_idx) as isize))).last_bl_tag_done) as i32));
 };
}
 };
        if (((*(payload)).irq_data) == ((((255 as i32)) as u32))) {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1359 as i32), ((b"%s%u Debug genirq received\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
            payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
            return;
        }
        mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        mutex_lock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fifo_lock)) as *mut mutex));
        if (atomic_read((((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).work_record)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            atomic_dec((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).work_record)) as *mut atomic_t));
        }
        if (list_empty((((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_request_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1373 as i32), ((b"Fifo list empty, idx %d tag %d arb %d\0".as_ptr()) as *const u8), fifo_idx, (*(payload)).irq_data, (*(core)).arbitration);
 };
            mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).fifo_lock)) as *mut mutex));
            mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
            payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
            return;
        }
        if ((((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).last_bl_tag_done) as u32)) != ((*(payload)).irq_data)) {
            ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).last_bl_tag_done = (((*(payload)).irq_data) as u8);
            {
                { { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_request_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(node)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_cdm_bl_cb_request_entry = tnode; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(tnode)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(node)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((fifo_idx) as isize))).bl_request_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(node)).request_type) == ((((1 as i32)) as u32))) {
                        if (!((*(node)).fast_callback_enabled)) {
                            cam_cdm_notify_clients(cdm_hw, (0 as u32), ((node) as *mut core::ffi::c_void));
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1391 as i32), ((b"Fast callback is enabled and client is notified at ISR already\0".as_ptr()) as *const u8));
 };
}
 };
                        }
                    } else {
                        if (((*(node)).request_type) == ((((2 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1394 as i32), ((b"Invalid node=%pK %d\0".as_ptr()) as *const u8), node, (*(node)).request_type);
 };
                        }
                    }
                    list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
                    if (((((*(node)).bl_tag) as u32)) == ((*(payload)).irq_data)) {
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
                        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
                        break '__kf_loop_1;
                    }
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
                    node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
                }
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1409 as i32), ((b"Skip GenIRQ, tag 0x%x fifo %d\0".as_ptr()) as *const u8), (*(payload)).irq_data, (*(payload)).fifo_idx);
 };
        }
        mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset(((*(payload)).fifo_idx) as isize))).fifo_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    }
    if ((((*(payload)).irq_status) & ((((4 as i32)) as u32)))) != 0 {
        if (((generic_test_bit((((*(payload)).fifo_idx) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32)) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1420 as i32), ((b"%s%u HW BL done IRQ\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
}
 };
            complete((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset(((*(payload)).fifo_idx) as isize))).bl_complete)) as *mut completion));
        }
    }
    if ((((*(payload)).irq_status) & ((((458752 as i32)) as u32)))) != 0 {
        let mut reset_hw_hdl: i32 = (0 as i32);
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (1 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1430 as i32), ((b"%s%u Error IRQ status %d\n\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index, (*(payload)).irq_status);
 };
 };
        set_bit((((5 as i32)) as i64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *mut u64));
        mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
                mutex_lock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
            }
        }
        cam_hw_cdm_dump_core_debug_registers(cdm_hw, ((1 as i32)) != 0);
        if ((((*(payload)).irq_status) & ((((65536 as i32)) as u32)))) != 0 {
            node = { let mut head__: *mut list_head = (((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset(((*(payload)).fifo_idx) as isize))).bl_request_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry) }) };
            if ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry))) {
                if (((*(node)).request_type) == ((((1 as i32)) as u32))) {
                    cam_cdm_notify_clients(cdm_hw, (((1 as i32)) as u32), ((node) as *mut core::ffi::c_void));
                } else {
                    if (((*(node)).request_type) == ((((2 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_work\0".as_ptr()) as *const u8), (1454 as i32), ((b"Invalid node=%pK %d\0".as_ptr()) as *const u8), node, (*(node)).request_type);
 };
                    }
                }
                list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_3; }
                mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
            }
        }
        if ((((*(payload)).irq_status) & ((((65536 as i32)) as u32)))) != 0 {
            cam_hw_cdm_reset_hw(cdm_hw, ((reset_hw_hdl) as u32));
        }
        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        if (!(((((*(payload)).irq_status) & ((((65536 as i32)) as u32)))) != 0)) {
            clear_bit((((5 as i32)) as i64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *mut u64));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
    payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
}

// source line 1480
unsafe extern "C" fn cam_hw_cdm_iommu_fault_handler(mut pf_info: *mut cam_smmu_pf_info) {
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut pvt_data: *mut cam_cdm_private_dt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
                if (!(!(pf_info).is_null())) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1488 as i32), ((b"pf_info is null\0".as_ptr()) as *const u8));
 };
                    return;
                }
                if (!(!((*(pf_info)).token).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                cdm_hw = (((*(pf_info)).token) as *mut cam_hw_info);
                core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
                pvt_data = ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data);
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (1 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1497 as i32), ((b"Page fault iova addr %pK\n\0".as_ptr()) as *const u8), (((*(pf_info)).iova) as *mut core::ffi::c_void));
 };
 };
                if (((((*(pf_info)).pid) == ((*(pvt_data)).pid))) && ((((*(pf_info)).mid) == ((*(pvt_data)).mid)))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    return;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: handle_cdm_pf
            1 => {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1508 as i32), ((b"Page Fault on %s%u, flags: %u, status: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id, (*(core)).flags, (*(core)).cdm_status);
 };
                set_bit((((8 as i32)) as i64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *mut u64));
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
                        mutex_lock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
                    }
                }
                if (((*(cdm_hw)).hw_state) == ((((1 as i32)) as u32))) {
                    cam_hw_cdm_dump_core_debug_registers(cdm_hw, ((1 as i32)) != 0);
                } else {
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1522 as i32), ((b"%s%u hw is power in off state\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*((*((*(core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
                        mutex_unlock((((&raw mut ((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
                    }
                }
                cam_cdm_notify_clients(cdm_hw, (((2 as i32)) as u32), ((pf_info) as *mut core::ffi::c_void));
                rc = cam_cdm_pf_stream_off_all_clients(cdm_hw);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1533 as i32), ((b"Stream off failed for %s%u rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id, rc);
 };
                }
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_iommu_fault_handler\0".as_ptr()) as *const u8), (1536 as i32), ((b"Invalid token\0".as_ptr()) as *const u8));
 };
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut cdm_hw: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut cdm_core: *mut cam_cdm = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    let mut payload: [*mut cam_cdm_work_payload; 4] = { let mut __init: [*mut cam_cdm_work_payload; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
__init };
    let mut rst_done_cnt: u8 = (0 as u8);
    let mut user_data: u32 = (0 as u32);
    let mut inline_irq_data: u32 = 0 as u32;
    let mut irq_status: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut irq_context_summary: u32 = (((15 as i32)) as u32);
    let mut work_status: bool = false;
    let mut i: i32 = 0 as i32;
    let mut fast_complete: *mut completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1556 as i32), ((b"Got irq hw_version 0x%x from %s%u\0".as_ptr()) as *const u8), (*(cdm_core)).hw_version, (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
    cam_hw_util_hw_lock(cdm_hw);
    if (((*(cdm_hw)).hw_state) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1559 as i32), ((b"CDM is in power down state\0".as_ptr()) as *const u8));
 };
}
 };
        cam_hw_util_hw_unlock(cdm_hw);
        return (((1 as i32)) as u32);
    }
    if (((*(cdm_core)).hw_version) >= ((((536936448 as i32)) as u32))) {
        if cam_cdm_read_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).irq_context_status, (((&raw mut (irq_context_summary))) as *mut u32)) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1567 as i32), ((b"Failed to read CDM HW IRQ status\0".as_ptr()) as *const u8));
 };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo_irq))) { break '__kf_loop_1; }
            if (!(((((((1 as u64)) << ((i) as u32))) & (((irq_context_summary) as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            if cam_cdm_read_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_status, (((((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1579 as i32), ((b"Failed to read %s%u HW IRQ status\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
            }
            if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_clear, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1586 as i32), ((b"Failed to Write %s%u HW IRQ Clear\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
            }
        }
    }
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset(((0 as i32)) as isize)))).irq_clear_cmd, (((1 as i32)) as u32)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1594 as i32), ((b"Failed to Write %s%u HW IRQ clr cmd\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
    }
    if cam_cdm_read_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).usr_data, (((&raw mut (user_data))) as *mut u32)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1600 as i32), ((b"Failed to read %s%u HW IRQ data\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
    }
    cam_hw_util_hw_unlock(cdm_hw);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo_irq))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) & ((((1 as i32)) as u32)))) != 0 {
                { let __old = rst_done_cnt; let __nv = (__old).wrapping_add(1); rst_done_cnt = __nv; __old };
                continue '__kf_loop_2;
            }
            if ((((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) & ((((2 as i32)) as u32)))) != 0 {
                inline_irq_data = ((((user_data) >> ((((i).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)));
                if ((inline_irq_data) == ((((255 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1618 as i32), ((b"Debug gen_irq received\0".as_ptr()) as *const u8));
 };
                }
                atomic_inc((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_record)) as *mut atomic_t));
                spin_lock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock));
                fast_complete = (*((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((inline_irq_data) as isize));
                if !(fast_complete).is_null() {
                    complete_all(fast_complete);
                    (*((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((inline_irq_data) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
                }
                spin_unlock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1634 as i32), ((b"Rcvd of fifo %d userdata 0x%x tag 0x%x irq_stat 0x%x\0".as_ptr()) as *const u8), i, user_data, inline_irq_data, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            trace_cam_log_event(((b"CDM_DONE\0".as_ptr()) as *const u8), ((b"CDM_DONE_IRQ\0".as_ptr()) as *const u8), (((*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) as u64), ((((*(cdm_hw)).soc_info).index) as u64));
            if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_clear, (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1642 as i32), ((b"Failed to Write %s%u HW IRQ Clear\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
                return (((1 as i32)) as u32);
            }
            (*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (2080 as u32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1646 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cdm_work_payload);
            if (!(!((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize))).is_null())) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1649 as i32), ((b"failed to allocate memory for fifo %d payload\0".as_ptr()) as *const u8), i);
 };
                continue '__kf_loop_2;
            }
            (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).fifo_idx = i;
            (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).irq_status = (*((((&raw mut (irq_status))) as *mut u32)).wrapping_offset((i) as isize));
            (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).hw = cdm_hw;
            (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).irq_data = inline_irq_data;
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                {
                    __init_work((((&raw mut (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).work)) as *mut work_struct))).func = Some(cam_hw_cdm_work);
                }
            }
            (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).workq_scheduled_ts = ktime_get();
            work_status = queue_work(((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_queue, (((&raw mut (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).work)) as *mut work_struct));
            if ((((work_status) as i32)) == ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1670 as i32), ((b"Failed to queue work for FIFO: %d irq=0x%x\0".as_ptr()) as *const u8), i, (*((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)))).irq_status);
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((((&raw mut (payload))) as *mut *mut cam_cdm_work_payload)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_work_payload);
            }
        }
    }
    if ((((rst_done_cnt) as u32)) == ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo_irq)) {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1678 as i32), ((b"%s%u HW reset done IRQ\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
        complete((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
    }
    if (((((rst_done_cnt) as i32)) != 0) && (((((rst_done_cnt) as u32)) != ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo_irq)))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_irq\0".as_ptr()) as *const u8), (1687 as i32), ((b"%s%u Reset IRQ received for %d fifos instead of %d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, ((rst_done_cnt) as i32), (*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo_irq);
 };
    }
    return (((1 as i32)) as u32);
}

// source line 1691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_reset_hw(mut cdm_hw: *mut cam_hw_info, mut handle: u32) -> i32 {
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut time_left: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut reset_val: i32 = 0 as i32;
    '__lbl_end: {
        cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
        soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
        rc = ((5 as i32)).wrapping_neg();
        reset_val = (1 as i32);
        cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
                mutex_lock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
            }
        }
        set_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
        reinit_completion((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
        cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
        if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).rst_cmd, ((reset_val) as u32)) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_reset_hw\0".as_ptr()) as *const u8), (1713 as i32), ((b"Failed to Write %s%u HW reset\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_reset_hw\0".as_ptr()) as *const u8), (1717 as i32), ((b"Waiting for %s%u HW reset done\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
        time_left = ((cam_common_wait_for_completion_timeout((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion), msecs_to_jiffies((((300 as i32)) as u32)))) as i64);
        if ((time_left) <= ((0 as i64))) {
            rc = ((110 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_reset_hw\0".as_ptr()) as *const u8), (1727 as i32), ((b"%s%u HW reset Wait failed rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, rc);
 };
            cam_hw_cdm_dump_core_debug_registers(cdm_hw, ((0 as i32)) != 0);
            cam_hw_cdm_pause_core(cdm_hw, ((0 as i32)) != 0);
            break '__lbl_end;
        }
        rc = cam_hw_cdm_set_cdm_core_cfg(cdm_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_reset_hw\0".as_ptr()) as *const u8), (1738 as i32), ((b"Failed to configure %s%u rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, rc);
 };
            break '__lbl_end;
        }
        rc = cam_hw_cdm_set_cdm_blfifo_cfg(cdm_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_reset_hw\0".as_ptr()) as *const u8), (1746 as i32), ((b"Failed to configure %s%u fifo rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, rc);
 };
            break '__lbl_end;
        }
        cam_hw_cdm_reset_cleanup(cdm_hw, handle);
    } // label: end
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
            mutex_unlock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    return rc;
    0 as i32
}

// source line 1759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_handle_error_info(mut cdm_hw: *mut cam_hw_info, mut handle: u32) -> i32 {
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut time_left: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut reset_hw_hdl: i32 = 0 as i32;
    let mut current_bl_data: u32 = 0 as u32;
    let mut current_fifo: u32 = 0 as u32;
    let mut current_tag: u32 = 0 as u32;
    let mut reset_val: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut head__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut pos__: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    '__lbl_end: {
        cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
        rc = ((5 as i32)).wrapping_neg();
        reset_hw_hdl = (0 as i32);
        current_bl_data = (0 as u32);
        current_fifo = (0 as u32);
        current_tag = (0 as u32);
        reset_val = (1 as i32);
        soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
        cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
                mutex_lock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
            }
        }
        reinit_completion((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
        set_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
        set_bit((((6 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
        if (((*(cdm_hw)).hw_state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1781 as i32), ((b"CDM is in power down state\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
        rc = ((cam_cdm_read_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).current_bl_len, (((&raw mut (current_bl_data))) as *mut u32))) as i32);
        current_fifo = (((((((12582912 as i32)) as u32)) & (current_bl_data))) >> (((22 as i32)) as u32));
        current_tag = (((((4278190080 as u32)) & (current_bl_data))) >> (((24 as i32)) as u32));
        if ((current_fifo) >= ((((4 as i32)) as u32))) {
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1803 as i32), ((b"Hang detected for %s%u's fifo %d with tag 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, current_fifo, current_tag);
 };
        cam_hw_cdm_dump_core_debug_registers(cdm_hw, ((0 as i32)) != 0);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
                if (!((((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth) != 0)) {
                    continue '__kf_loop_2;
                }
                reset_val = ((reset_val) | ((((1 as i32)) << ((((i).wrapping_add((3 as i32)))) as u32))));
                if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_mask, (((458755 as i32)) as u32)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1817 as i32), ((b"Failed to Write CDM HW IRQ mask\0".as_ptr()) as *const u8));
 };
                    break '__lbl_end;
                }
            }
        }
        if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).rst_cmd, ((reset_val) as u32)) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1824 as i32), ((b"Failed to Write CDM HW reset\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1828 as i32), ((b"Waiting for CDM HW resetdone\0".as_ptr()) as *const u8));
 };
}
 };
        time_left = ((cam_common_wait_for_completion_timeout((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion), msecs_to_jiffies((((300 as i32)) as u32)))) as i64);
        if ((time_left) <= ((0 as i64))) {
            rc = ((110 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1835 as i32), ((b"CDM HW reset Wait failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            set_bit((((7 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
        }
        rc = cam_hw_cdm_set_cdm_core_cfg(cdm_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1842 as i32), ((b"Failed to configure CDM rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = cam_hw_cdm_set_cdm_blfifo_cfg(cdm_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1849 as i32), ((b"Failed to configure CDM fifo rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        node = { let mut head__: *mut list_head = (((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((current_fifo) as isize))).bl_request_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry) }) };
        if ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry))) {
            if (((*(node)).request_type) == ((((1 as i32)) as u32))) {
                cam_cdm_notify_clients(cdm_hw, (((7 as i32)) as u32), ((node) as *mut core::ffi::c_void));
            } else {
                if (((*(node)).request_type) == ((((2 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_handle_error_info\0".as_ptr()) as *const u8), (1864 as i32), ((b"Invalid node=%pK %d\0".as_ptr()) as *const u8), node, (*(node)).request_type);
 };
                }
            }
            list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
        }
        cam_hw_cdm_reset_cleanup(cdm_hw, ((reset_hw_hdl) as u32));
    } // label: end
    clear_bit((((6 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    clear_bit((((7 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_3; }
            mutex_unlock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    return rc;
    0 as i32
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_flush_hw(mut cdm_hw: *mut cam_hw_info, mut handle: u32) -> i32 {
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = (0 as i32);
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    set_bit((((6 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    rc = cam_hw_cdm_reset_hw(cdm_hw, handle);
    clear_bit((((6 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    return rc;
}

// source line 1896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_hang_detect(mut cdm_hw: *mut cam_hw_info, mut handle: u32) -> i32 {
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            if (atomic_read((((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_record)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_hw_cdm_hang_detect\0".as_ptr()) as *const u8), (1912 as i32), ((b"fifo: %d Workqueue got delayed for %s%u, work_record :%u\0".as_ptr()) as *const u8), i, (*(soc_info)).label_name, (*(soc_info)).index, atomic_read((((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_record)) as *mut atomic_t)) as *const atomic_t)));
 };
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_get_cdm_config(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut override_family: u32 = 0 as u32;
    let mut override_version: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_disable_platform_resource: {
            soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
            core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
            rc = (0 as i32);
            ret = (0 as i32);
            core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
            soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
            if (!(cam_vmrm_no_register_read_on_bind())) {
                rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_info)).lowest_clk_level, ((1 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1934 as i32), ((b"Enable platform failed for dev %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
                    break '__lbl_end;
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1938 as i32), ((b"%s%u init success\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
                    (*(cdm_hw)).hw_state = (((1 as i32)) as u32);
                }
                if cam_cdm_read_hw_reg(cdm_hw, (*((*((*(core)).offsets)).cmn_reg)).cdm_hw_version, (((&raw mut (*(core)).hw_version)) as *mut u32)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1945 as i32), ((b"Failed to read HW Version for %s%u\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_disable_platform_resource;
                }
                if !((*((*((*(core)).offsets)).cmn_reg)).cam_version).is_null() {
                    if cam_cdm_read_hw_reg(cdm_hw, (*((*((*((*(core)).offsets)).cmn_reg)).cam_version)).hw_version, (((&raw mut (*(core)).hw_family_version)) as *mut u32)) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1955 as i32), ((b"Failed to read %s%d family Version\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
                        rc = ((5 as i32)).wrapping_neg();
                        break '__lbl_disable_platform_resource;
                    }
                }
            } else {
                rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"override-cdm-family\0".as_ptr()) as *const u8), (((&raw mut (*(core)).hw_family_version)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1967 as i32), ((b"no cdm family\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"override-cdm-version\0".as_ptr()) as *const u8), (((&raw mut (*(core)).hw_version)) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1974 as i32), ((b"no cdm version\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            }
            if cam_presil_mode_enabled() {
                override_family = (0 as u32);
                override_version = (0 as u32);
                rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"override-cdm-family\0".as_ptr()) as *const u8), (((&raw mut (override_family))) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1988 as i32), ((b"no cdm family override,using current hw family 0x%x\0".as_ptr()) as *const u8), (*(core)).hw_family_version);
 };
                } else {
                    (*(core)).hw_family_version = override_family;
                }
                rc = of_property_read_u32(((((*((*(soc_info)).pdev)).dev).of_node) as *const device_node), ((b"override-cdm-version\0".as_ptr()) as *const u8), (((&raw mut (override_version))) as *mut u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (1997 as i32), ((b"no cdm version override,using current hw version 0x%x\0".as_ptr()) as *const u8), (*(core)).hw_version);
 };
                    rc = (0 as i32);
                } else {
                    (*(core)).hw_version = override_version;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (2007 as i32), ((b"%s%d Hw version read success family =%x hw =%x\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, (*(core)).hw_family_version, (*(core)).hw_version);
 };
}
 };
            (*(core)).ops = cam_cdm_get_ops((*(core)).hw_version, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_version), ((0 as i32)) != 0);
            if (!(!((*(core)).ops).is_null())) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (2014 as i32), ((b"Failed to util ops for cdm hw name %s\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_disable_platform_resource;
            }
        } // label: disable_platform_resource
        if cam_vmrm_no_register_read_on_bind() {
            return rc;
        }
        ret = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
        if (ret) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (2025 as i32), ((b"disable platform failed for dev %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_get_cdm_config\0".as_ptr()) as *const u8), (2028 as i32), ((b"%s%d Deinit success\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
            (*(cdm_hw)).hw_state = (0 as u32);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_init(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reset_hw_hdl: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_end: {
        '__lbl_disable_return: {
            cdm_hw = ((hw_priv) as *mut cam_hw_info);
            soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
            cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
            reset_hw_hdl = (0 as i32);
            flags = (0 as u64);
            if (!(!(hw_priv).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
            cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
            rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_info)).lowest_clk_level, ((1 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_init\0".as_ptr()) as *const u8), (2054 as i32), ((b"Enable platform failed for %s%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
                break '__lbl_end;
            }
            flags = cam_hw_util_hw_lock_irqsave(cdm_hw);
            (*(cdm_hw)).hw_state = (((1 as i32)) as u32);
            cam_hw_util_hw_unlock_irqrestore(cdm_hw, flags);
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_init\0".as_ptr()) as *const u8), (2062 as i32), ((b"Enable soc done for %s%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
            clear_bit((((5 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    clear_bit(((i) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
                    reinit_completion((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_complete)) as *mut completion));
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
                    ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).last_bl_tag_done = ((((1 as i32)).wrapping_neg()) as u8);
                    atomic_set((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_record)) as *mut atomic_t), (0 as i32));
                }
            }
            rc = cam_hw_cdm_reset_hw(cdm_hw, ((reset_hw_hdl) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_init\0".as_ptr()) as *const u8), (2080 as i32), ((b"%s%u HW reset Wait failed rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, rc);
 };
                break '__lbl_disable_return;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_init\0".as_ptr()) as *const u8), (2084 as i32), ((b"%s%u Init success\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
            return (0 as i32);
        } // label: disable_return
        rc = ((5 as i32)).wrapping_neg();
        flags = cam_hw_util_hw_lock_irqsave(cdm_hw);
        (*(cdm_hw)).hw_state = (0 as u32);
        cam_hw_util_hw_unlock_irqrestore(cdm_hw, flags);
        cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    } // label: end
    return rc;
    0 as i32
}

// source line 2097
#[inline(always)]
unsafe extern "C" fn cam_hw_cdm_clear_bl_requests(mut cdm_core: *mut cam_cdm) {
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut tnode: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut flags: u64 = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            {
                { { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_request_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(node)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_cdm_bl_cb_request_entry = tnode; node = __v; __v }; { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(tnode)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; tnode = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(node)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_request_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del_init((((&raw mut (*(node)).entry)) as *mut list_head));
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
                    node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
                }
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_3; }
                    (*((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
                }
            }
            spin_unlock_irqrestore((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete_lock)) as *mut spinlock), flags);
        }
    }
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_pf_deinit(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = (0 as u64);
    if (!(!(hw_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    cam_hw_cdm_clear_bl_requests(cdm_core);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
            mutex_unlock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    flags = cam_hw_util_hw_lock_irqsave(cdm_hw);
    (*(cdm_hw)).hw_state = (0 as u32);
    cam_hw_util_hw_unlock_irqrestore(cdm_hw, flags);
    rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_pf_deinit\0".as_ptr()) as *const u8), (2151 as i32), ((b"disable platform failed for %s%u\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_pf_deinit\0".as_ptr()) as *const u8), (2154 as i32), ((b"%s%u Deinit success\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
    }
    return rc;
}

// source line 2159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_deinit(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut reset_val: u32 = (((1 as i32)) as u32);
    let mut time_left: i64 = 0 as i64;
    let mut flags: u64 = (0 as u64);
    if (!(!(hw_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info);
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    cam_hw_cdm_clear_bl_requests(cdm_core);
    set_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    reinit_completion((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
    cam_hw_cdm_pause_core(cdm_hw, ((1 as i32)) != 0);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_2; }
            if (!((((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth) != 0)) {
                continue '__kf_loop_2;
            }
            reset_val = ((reset_val) | ((((((1 as i32)) << ((((i).wrapping_add((3 as i32)))) as u32))) as u32)));
            if cam_cdm_write_hw_reg(cdm_hw, (*((*((((&raw mut (*((*(cdm_core)).offsets)).irq_reg)) as *mut *const cam_cdm_irq_regs)).wrapping_offset((i) as isize)))).irq_mask, (((458755 as i32)) as u32)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2196 as i32), ((b"Failed to Write CDM HW IRQ mask\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    if cam_cdm_write_hw_reg(cdm_hw, (*((*((*(cdm_core)).offsets)).cmn_reg)).rst_cmd, reset_val) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2202 as i32), ((b"Failed to Write CDM HW reset\0".as_ptr()) as *const u8));
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2206 as i32), ((b"Waiting for %s%u HW reset done\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
    time_left = ((cam_common_wait_for_completion_timeout((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion), msecs_to_jiffies((((300 as i32)) as u32)))) as i64);
    if ((time_left) <= ((0 as i64))) {
        rc = ((110 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2214 as i32), ((b"%s%u HW reset Wait failed rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index, rc);
 };
    }
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(cdm_core)).cdm_status)) as *mut u64)) as *mut u64));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*((*(cdm_core)).offsets)).reg_data)).num_bl_fifo))) { break '__kf_loop_3; }
            mutex_unlock((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex));
        }
    }
    flags = cam_hw_util_hw_lock_irqsave(cdm_hw);
    (*(cdm_hw)).hw_state = (0 as u32);
    cam_hw_util_hw_unlock_irqrestore(cdm_hw, flags);
    rc = cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2227 as i32), ((b"disable platform failed for %s%u\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_deinit\0".as_ptr()) as *const u8), (2230 as i32), ((b"%s%u Deinit success\0".as_ptr()) as *const u8), (*(soc_info)).label_name, (*(soc_info)).index);
 };
}
 };
    }
    return rc;
}

// source line 2276
unsafe extern "C" fn cam_cdm_test_irq_line(mut hw_priv: *mut core::ffi::c_void) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 2289
unsafe extern "C" fn cam_cdm_test_irq_line_at_probe(mut cdm_hw: *mut cam_hw_info) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 2295
unsafe extern "C" fn cam_hw_cdm_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cdm_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut soc_private: *mut cam_cdm_private_dt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
    let mut cpas_parms: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut cdm_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut work_q_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut irq_data: [*mut core::ffi::c_void; 2] = core::mem::zeroed::<[*mut core::ffi::c_void; 2]>();
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__6: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_release_mem: {
        '__lbl_release_private_mem: {
            '__lbl_unlock_release_mem: {
                '__lbl_destroy_non_secure_hdl: {
                    '__lbl_failed_workq_create: {
                        '__lbl_release_platform_resource: {
                            '__lbl_cpas_unregister: {
                                '__lbl_cpas_stop: {
                                    len = (0 as i32);
                                    cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                                    cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                                    cdm_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
                                    soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
                                    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                                    irq_data = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
                                    microsec = (0 as i64);
                                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                                    cdm_hw_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2311 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                                    if (!(!(cdm_hw_intf).is_null())) {
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    cdm_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2315 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                                    if (!(!(cdm_hw).is_null())) {
                                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
                                        cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    (*(cdm_hw)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((4784u64), (3264 as u32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2322 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((4784u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((4784u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                                    if (!(!((*(cdm_hw)).core_info).is_null())) {
                                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
                                        cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
                                        cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    (*(cdm_hw)).hw_state = (0 as u32);
                                    ((*(cdm_hw)).soc_info).pdev = pdev;
                                    ((*(cdm_hw)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                                    ((*(cdm_hw)).soc_info).dev_name = (*(pdev)).name;
                                    (*(cdm_hw_intf)).hw_type = (((1 as i32)) as u32);
                                    (*(cdm_hw)).open_count = (0 as u32);
                                    {
                                        __mutex_init((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex), ((b"&cdm_hw->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                    }
                                    cam_hw_util_init_hw_lock(cdm_hw);
                                    init_completion((((&raw mut (*(cdm_hw)).hw_complete)) as *mut completion));
                                    rc = cam_hw_cdm_soc_get_dt_properties(cdm_hw, (((&raw const (msm_cam_hw_cdm_dt_match))) as *const of_device_id));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2343 as i32), ((b"Failed to get dt properties\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_release_mem;
                                    }
                                    (*(cdm_hw_intf)).hw_idx = ((*(cdm_hw)).soc_info).index;
                                    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
                                    soc_private = ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data);
                                    if (((((*(soc_private)).dt_cdm_shared) as i32)) == ((1 as i32))) {
                                        (*(cdm_core)).flags = (0 as u32);
                                    } else {
                                        (*(cdm_core)).flags = (((1 as i32)) as u32);
                                    }
                                    (*(cdm_core)).id = cam_hw_cdm_get_id_by_name((((&raw mut (*(cdm_core)).name)) as *mut u8));
                                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2357 as i32), ((b"cdm_name %s\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
}
 };
                                    if (((*(cdm_core)).id) >= ((((11 as i32)) as u32))) {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2361 as i32), ((b"Failed to get CDM HW name for %s\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
                                        break '__lbl_release_private_mem;
                                    }
                                    init_completion((((&raw mut (*(cdm_core)).reset_complete)) as *mut completion));
                                    (*(cdm_hw_intf)).hw_priv = ((cdm_hw) as *mut core::ffi::c_void);
                                    ((*(cdm_hw_intf)).hw_ops).get_hw_caps = Some(cam_cdm_get_caps);
                                    ((*(cdm_hw_intf)).hw_ops).init = Some(cam_hw_cdm_init);
                                    ((*(cdm_hw_intf)).hw_ops).deinit = Some(cam_hw_cdm_deinit);
                                    ((*(cdm_hw_intf)).hw_ops).start = Some(cam_cdm_stream_start);
                                    ((*(cdm_hw_intf)).hw_ops).stop = Some(cam_cdm_stream_stop);
                                    ((*(cdm_hw_intf)).hw_ops).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                    ((*(cdm_hw_intf)).hw_ops).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                    ((*(cdm_hw_intf)).hw_ops).process_cmd = Some(cam_cdm_process_cmd);
                                    ((*(cdm_hw_intf)).hw_ops).test_irq_line = Some(cam_cdm_test_irq_line);
                                    mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2379 as i32), ((b"type %d index %d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
}
 };
                                    platform_set_drvdata(pdev, ((cdm_hw_intf) as *mut core::ffi::c_void));
                                    snprintf((((&raw mut (cdm_name))) as *mut u8), (128u64), ((b"%s\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name);
                                    rc = cam_smmu_get_handle((((&raw mut (cdm_name))) as *mut u8), (((&raw mut ((*(cdm_core)).iommu_hdl).non_secure)) as *mut i32));
                                    if ((rc) < ((0 as i32))) {
                                        if ((rc) != (((114 as i32)).wrapping_neg())) {
                                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2390 as i32), ((b"%s get iommu handle failed, rc = %d\0".as_ptr()) as *const u8), (((&raw mut (cdm_name))) as *mut u8), rc);
 };
                                            break '__lbl_unlock_release_mem;
                                        }
                                        rc = (0 as i32);
                                    }
                                    cam_smmu_set_client_page_fault_handler(((*(cdm_core)).iommu_hdl).non_secure, Some(cam_hw_cdm_iommu_fault_handler), ((cdm_hw) as *mut core::ffi::c_void));
                                    ((*(cdm_core)).iommu_hdl).secure = ((1 as i32)).wrapping_neg();
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_1: bool = true;
                                        '__kf_loop_1: loop {
                                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                                            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_request_list)) as *mut list_head));
                                            {
                                                __mutex_init((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fifo_lock)) as *mut mutex), ((b"&cdm_core->bl_fifo[i].fifo_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                                            }
                                            init_completion((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_complete)) as *mut completion));
                                            {
                                                spinlock_check((((&raw mut (*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo))).fast_complete_lock)) as *mut spinlock));
                                                (*((((&raw mut (*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo))).fast_complete_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                            }
                                            {
                                                j = (0 as i32);
                                                let mut __kf_first_2: bool = true;
                                                '__kf_loop_2: loop {
                                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                                    if !(((j) < ((64 as i32)))) { break '__kf_loop_2; }
                                                    (*((((&raw mut ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).fast_complete)) as *mut *mut completion)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
                                                }
                                            }
                                            len = ((sized_strscpy((((&raw mut (work_q_name))) as *mut u8), ((*(cdm_hw)).soc_info).label_name, (128 as u64))) as i32);
                                            snprintf(((((&raw mut (work_q_name))) as *mut u8)).wrapping_offset((len) as isize), (((128u64)).wrapping_sub(((len) as u64))), ((b"%d_%d\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).index, i);
                                            ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_queue = { { let mut _res__6: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__7: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__6 = alloc_workqueue_noprof((((((&raw mut (work_q_name))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (5 as i32));
    {
    }
} else {
    _res__6 = alloc_workqueue_noprof((((((&raw mut (work_q_name))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (5 as i32));
}
_res__6 } };
                                            if (!(!(((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_queue).is_null())) {
                                                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2419 as i32), ((b"Workqueue allocation failed for FIFO %d, cdm %s\0".as_ptr()) as *const u8), i, (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
                                                break '__lbl_failed_workq_create;
                                            }
                                            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2423 as i32), ((b"wq %s\0".as_ptr()) as *const u8), (((&raw mut (work_q_name))) as *mut u8));
 };
}
 };
                                        }
                                    }
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_3: bool = true;
                                        '__kf_loop_3: loop {
                                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((((i) as u32)) < (((*(cdm_hw)).soc_info).irq_count))) { break '__kf_loop_3; }
                                            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = ((cdm_hw) as *mut core::ffi::c_void);
                                        }
                                    }
                                    rc = cam_soc_util_request_platform_resource((((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info), Some(cam_hw_cdm_irq), (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2435 as i32), ((b"Failed to request platform resource for %s%u\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
                                        break '__lbl_destroy_non_secure_hdl;
                                    }
                                    ((*(cdm_hw)).soc_info).hw_id = (((((13056 as i32)) as u32)).wrapping_add(((*(cdm_hw)).soc_info).index));
                                    rc = cam_vmvm_populate_hw_instance_info((((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2443 as i32), ((b" cdm %d hw instance populate failed: %d\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).index, rc);
 };
                                        break '__lbl_release_platform_resource;
                                    }
                                    (cpas_parms).cam_cpas_client_cb = Some(cam_cdm_cpas_cb);
                                    (cpas_parms).cell_index = ((*(cdm_hw)).soc_info).index;
                                    (cpas_parms).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                                    (cpas_parms).userdata = ((cdm_hw_intf) as *mut core::ffi::c_void);
                                    sized_strscpy((((&raw mut (cpas_parms).identifier)) as *mut u8), ((*(cdm_hw)).soc_info).label_name, (((128 as i32)) as u64));
                                    rc = cam_cpas_register_client((((&raw mut (cpas_parms))) as *mut cam_cpas_register_params));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2455 as i32), ((b"Virtual CDM CPAS registration failed\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_release_platform_resource;
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2459 as i32), ((b"CPAS registration successful handle=%d\0".as_ptr()) as *const u8), (cpas_parms).client_handle);
 };
}
 };
                                    (*(cdm_core)).cpas_handle = (cpas_parms).client_handle;
                                    if (!(cam_vmrm_no_register_read_on_bind())) {
                                        rc = cam_cdm_util_cpas_start(cdm_hw);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2465 as i32), ((b"CPAS start failed\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_cpas_unregister;
                                        }
                                    }
                                    rc = cam_hw_cdm_get_cdm_config(cdm_hw);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2472 as i32), ((b"Failed to get cdm configuration rc = %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_cpas_stop;
                                    }
                                    if (((*(cdm_core)).hw_version) < ((((536870912 as i32)) as u32))) {
                                        {
                                            i = (0 as i32);
                                            let mut __kf_first_4: bool = true;
                                            '__kf_loop_4: loop {
                                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                if !(((i) < ((4 as i32)))) { break '__kf_loop_4; }
                                                ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth = (((64 as i32)) as u32);
                                                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2481 as i32), ((b"Setting FIFO%d length to %d\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth);
 };
}
 };
                                            }
                                        }
                                    } else {
                                        {
                                            i = (0 as i32);
                                            let mut __kf_first_5: bool = true;
                                            '__kf_loop_5: loop {
                                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                if !(((i) < ((4 as i32)))) { break '__kf_loop_5; }
                                                ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth = (*((((&raw mut (*(soc_private)).fifo_depth)) as *mut u32)).wrapping_offset((i) as isize));
                                                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2488 as i32), ((b"Setting FIFO%d length to %d\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).bl_depth);
 };
}
 };
                                            }
                                        }
                                    }
                                    (*(cdm_core)).arbitration = cam_cdm_get_arbitration_type((*(cdm_core)).hw_version, (*(cdm_core)).id);
                                    (*(cdm_core)).cdm_status = (0 as u64);
                                    (*(cdm_core)).ops = cam_cdm_get_ops((*(cdm_core)).hw_version, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_version), ((0 as i32)) != 0);
                                    if (!(!((*(cdm_core)).ops).is_null())) {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2503 as i32), ((b"Failed to util ops for %s%u HW\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).label_name, ((*(cdm_hw)).soc_info).index);
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_cpas_stop;
                                    }
                                    if (!(cam_cdm_set_cam_hw_version((*(cdm_core)).hw_version, (((&raw mut (*(cdm_core)).version)) as *mut cam_hw_version)))) {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2510 as i32), ((b"Failed to set cam hw version for hw\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_cpas_stop;
                                    }
                                    if (!(cam_vmrm_no_register_read_on_bind())) {
                                        rc = cam_cpas_stop((*(cdm_core)).cpas_handle);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2518 as i32), ((b"CPAS stop failed\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_cpas_unregister;
                                        }
                                    }
                                    rc = cam_cdm_intf_register_hw_cdm(cdm_hw_intf, soc_private, (((1 as i32)) as u32), (((&raw mut (*(cdm_core)).index)) as *mut u32));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2526 as i32), ((b"HW CDM Interface registration failed\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_cpas_unregister;
                                    }
                                    cam_cdm_test_irq_line_at_probe(cdm_hw);
                                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                                    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
                                    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                                    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
                                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2536 as i32), ((b"%s component bound successfully\0".as_ptr()) as *const u8), (((&raw mut (*(cdm_core)).name)) as *mut u8));
 };
}
 };
                                    return rc;
                                } // label: cpas_stop
                                if (!(cam_vmrm_no_register_read_on_bind())) {
                                    if (cam_cpas_stop((*(cdm_core)).cpas_handle)) != 0 {
                                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2543 as i32), ((b"CPAS stop failed\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                            } // label: cpas_unregister
                            if (cam_cpas_unregister_client((*(cdm_core)).cpas_handle)) != 0 {
                                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2547 as i32), ((b"CPAS unregister failed\0".as_ptr()) as *const u8));
 };
                            }
                        } // label: release_platform_resource
                        if (cam_soc_util_release_platform_resource((((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info))) != 0 {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2550 as i32), ((b"Release platform resource failed\0".as_ptr()) as *const u8));
 };
                        }
                    } // label: failed_workq_create
                    {
                        j = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < (i))) { break '__kf_loop_6; }
                            { let mut _wq: *mut workqueue_struct = ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((j) as isize))).work_queue;
__flush_workqueue(_wq);
 };
                            destroy_workqueue(((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((j) as isize))).work_queue);
                        }
                    }
                } // label: destroy_non_secure_hdl
                cam_smmu_set_client_page_fault_handler(((*(cdm_core)).iommu_hdl).non_secure, (Option::<unsafe extern "C" fn(*mut cam_smmu_pf_info)>::None), ((cdm_hw) as *mut core::ffi::c_void));
                if (cam_smmu_destroy_handle(((*(cdm_core)).iommu_hdl).non_secure)) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_bind\0".as_ptr()) as *const u8), (2560 as i32), ((b"Release iommu secure hdl failed\0".as_ptr()) as *const u8));
 };
                }
            } // label: unlock_release_mem
            mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        } // label: release_private_mem
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } });
        ((*(cdm_hw)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: release_mem
    mutex_destroy((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
    cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } });
    (*(cdm_hw)).core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
    cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    return rc;
    0 as i32
}

// source line 2577
unsafe extern "C" fn cam_hw_cdm_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut rc: i32 = ((16 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cdm_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    cdm_hw_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
    if (!(!(cdm_hw_intf).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2588 as i32), ((b"Failed to get dev private data\0".as_ptr()) as *const u8));
 };
        return;
    }
    cdm_hw = (((*(cdm_hw_intf)).hw_priv) as *mut cam_hw_info);
    if (!(!(cdm_hw).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2596 as i32), ((b"Failed to get hw private data for type=%d idx=%d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
        return;
    }
    cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if (!(!(cdm_core).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2604 as i32), ((b"Failed to get hw core data for type=%d idx=%d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx);
 };
        return;
    }
    if (((*(cdm_hw)).open_count) != ((0 as u32))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2611 as i32), ((b"Hw open count invalid type=%d idx=%d cnt=%d\0".as_ptr()) as *const u8), (*(cdm_hw_intf)).hw_type, (*(cdm_hw_intf)).hw_idx, (*(cdm_hw)).open_count);
 };
        return;
    }
    if (((*(cdm_hw)).hw_state) == ((((1 as i32)) as u32))) {
        rc = cam_hw_cdm_deinit(((cdm_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2618 as i32), ((b"Deinit failed for hw\0".as_ptr()) as *const u8));
 };
            return;
        }
    }
    rc = cam_cdm_intf_deregister_hw_cdm(cdm_hw_intf, ((((*(cdm_hw)).soc_info).soc_private) as *mut cam_cdm_private_dt_data), (((1 as i32)) as u32), (*(cdm_core)).index);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2627 as i32), ((b"HW_CDM interface deregistration failed: rd: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    rc = cam_cpas_unregister_client((*(cdm_core)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2632 as i32), ((b"CPAS unregister failed\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (cam_soc_util_release_platform_resource((((&raw mut (*(cdm_hw)).soc_info)) as *mut cam_hw_soc_info))) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2637 as i32), ((b"Release platform resource failed\0".as_ptr()) as *const u8));
 };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            { let mut _wq: *mut workqueue_struct = ((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_queue;
__flush_workqueue(_wq);
 };
            destroy_workqueue(((*((((&raw mut (*(cdm_core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset((i) as isize))).work_queue);
        }
    }
    cam_smmu_unset_client_page_fault_handler(((*(cdm_core)).iommu_hdl).non_secure, ((cdm_hw) as *mut core::ffi::c_void));
    if (cam_smmu_destroy_handle(((*(cdm_core)).iommu_hdl).non_secure)) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_component_unbind\0".as_ptr()) as *const u8), (2647 as i32), ((b"Release iommu secure hdl failed\0".as_ptr()) as *const u8));
 };
    }
    mutex_destroy((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cdm_hw)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    ((*(cdm_hw)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw_intf) as *const core::ffi::c_void)); } });
    cdm_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(cdm_hw)).core_info) as *const core::ffi::c_void)); } });
    (*(cdm_hw)).core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cdm_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cdm_hw) as *const core::ffi::c_void)); } });
    cdm_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
}

// source line 2665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_hw_cdm_probe\0".as_ptr()) as *const u8), (2669 as i32), ((b"Adding HW CDM component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_hw_cdm_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_hw_cdm_probe\0".as_ptr()) as *const u8), (2672 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_hw_cdm_component_ops))) as *const component_ops));
}

// source line 2693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_hw_cdm_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 2698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_hw_cdm_exit_module() {
    platform_driver_unregister((((&raw mut (cam_hw_cdm_driver))) as *mut platform_driver));
}

