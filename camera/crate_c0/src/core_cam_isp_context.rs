// ===========================================================================
// LAYER 1: Module Core Logic — cam_isp_context
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/cam_isp_context.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_apply_req"]
    fn trace_cam_apply_req(entity: *const u8, id: u32, req_id: u64, link_hdl: i32);
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_buf_done"]
    fn trace_cam_buf_done(ctx_type: *const u8, ctx: *mut cam_context, req: *mut cam_ctx_request);
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_context_state"]
    fn trace_cam_context_state(name: *const u8, ctx: *mut cam_context);
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_delay_detect"]
    fn trace_cam_delay_detect(entity: *const u8, text: *const u8, req_id: u64, ctx_id: u32, link_hdl: i32, session_hdl: i32, rc: i32);
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_isp_activated_irq"]
    fn trace_cam_isp_activated_irq(ctx: *mut cam_context, substate: u32, event: u32, timestamp: u64);
    #[link_name = "__kabi_wrap_camera_c0_t77_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut frame_interval_para: u32 = 0 as u32;
    pub static __param_str_frame_interval_para: [u8; 20] = [102u8, 114u8, 97u8, 109u8, 101u8, 95u8, 105u8, 110u8, 116u8, 101u8, 114u8, 118u8, 97u8, 108u8, 95u8, 112u8, 97u8, 114u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_frame_interval_para: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_frame_interval_para))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (frame_interval_para))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static isp_dev_name: [u8; 8] = [99u8, 97u8, 109u8, 45u8, 105u8, 115u8, 112u8, 0u8];
    pub static mut isp_ctx_debug: cam_isp_ctx_debug = unsafe { core::mem::zeroed() };
    pub static mut cam_isp_ctx_activated_state_machine_irq: [cam_isp_ctx_irq_ops; 7] = unsafe { { let mut __init: [cam_isp_ctx_irq_ops; 7] = core::mem::zeroed();
__init[0].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[0].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[0].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_sof);
__init[0].irq_ops[3] = Some(__cam_isp_ctx_notify_sof_in_activated_state);
__init[0].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[0].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_sof);
__init[0].irq_ops[6] = Some(__cam_isp_ctx_handle_secondary_events);
__init[1].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[1].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[1].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_applied_state);
__init[1].irq_ops[3] = Some(__cam_isp_ctx_epoch_in_applied);
__init[1].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[1].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_applied);
__init[1].irq_ops[6] = Some(__cam_isp_ctx_handle_secondary_events);
__init[2].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[2].irq_ops[1] = Some(__cam_isp_ctx_sof_in_epoch);
__init[2].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_epoch_bubble_state);
__init[2].irq_ops[3] = Some(__cam_isp_ctx_notify_sof_in_activated_state);
__init[2].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[2].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_epoch);
__init[2].irq_ops[6] = Some(__cam_isp_ctx_handle_secondary_events);
__init[3].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[3].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[3].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_epoch_bubble_state);
__init[3].irq_ops[3] = Some(__cam_isp_ctx_notify_sof_in_activated_state);
__init[3].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[3].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble);
__init[3].irq_ops[6] = Some(__cam_isp_ctx_handle_secondary_events);
__init[4].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[4].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[4].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_applied_state);
__init[4].irq_ops[3] = Some(__cam_isp_ctx_epoch_in_bubble_applied);
__init[4].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[4].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble_applied);
__init[4].irq_ops[6] = Some(__cam_isp_ctx_handle_secondary_events);
__init[5].irq_ops[0] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[5].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_hw_error);
__init[5].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_fs2_state_machine_irq: [cam_isp_ctx_irq_ops; 7] = unsafe { { let mut __init: [cam_isp_ctx_irq_ops; 7] = core::mem::zeroed();
__init[0].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[0].irq_ops[1] = Some(__cam_isp_ctx_fs2_sof_in_sof_state);
__init[0].irq_ops[2] = Some(__cam_isp_ctx_fs2_reg_upd_in_sof);
__init[0].irq_ops[3] = Some(__cam_isp_ctx_fs2_sof_in_sof_state);
__init[0].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[0].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[1].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[1].irq_ops[2] = Some(__cam_isp_ctx_fs2_reg_upd_in_applied_state);
__init[1].irq_ops[3] = Some(__cam_isp_ctx_epoch_in_applied);
__init[1].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[1].irq_ops[5] = Some(__cam_isp_ctx_fs2_buf_done_in_applied);
__init[2].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[2].irq_ops[1] = Some(__cam_isp_ctx_sof_in_epoch);
__init[2].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_epoch_bubble_state);
__init[2].irq_ops[3] = Some(__cam_isp_ctx_notify_sof_in_activated_state);
__init[2].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[2].irq_ops[5] = Some(__cam_isp_ctx_fs2_buf_done_in_epoch);
__init[3].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[3].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[3].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_epoch_bubble_state);
__init[3].irq_ops[3] = Some(__cam_isp_ctx_notify_sof_in_activated_state);
__init[3].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[3].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble);
__init[4].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[4].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[4].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_applied_state);
__init[4].irq_ops[3] = Some(__cam_isp_ctx_epoch_in_bubble_applied);
__init[4].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[4].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble_applied);
__init[5].irq_ops[0] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[5].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_hw_error);
__init[5].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_offline_state_machine_irq: [cam_isp_ctx_irq_ops; 7] = unsafe { { let mut __init: [cam_isp_ctx_irq_ops; 7] = core::mem::zeroed();
__init[0].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[0].irq_ops[1] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[2] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[1].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[1].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_applied_state);
__init[1].irq_ops[3] = Some(__cam_isp_ctx_offline_epoch_in_activated_state);
__init[1].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_applied);
__init[2].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[2].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[2].irq_ops[2] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[2].irq_ops[3] = Some(__cam_isp_ctx_offline_epoch_in_activated_state);
__init[2].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[2].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_epoch);
__init[5].irq_ops[0] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[1] = Some(__cam_isp_ctx_sof_in_activated_state);
__init[5].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_hw_error);
__init[5].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[4] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_activated_state_machine: [cam_ctx_ops; 7] = unsafe { { let mut __init: [cam_ctx_ops; 7] = core::mem::zeroed();
__init[0].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_sof);
__init[0].crm_ops.notify_frame_skip = Some(__cam_isp_ctx_apply_default_req_settings);
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[2].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_epoch);
__init[2].crm_ops.notify_frame_skip = Some(__cam_isp_ctx_apply_default_req_settings);
__init[2].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[3].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_bubble);
__init[3].crm_ops.notify_frame_skip = Some(__cam_isp_ctx_apply_default_req_settings);
__init[3].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[4].crm_ops.notify_frame_skip = Some(__cam_isp_ctx_apply_default_req_settings);
__init[4].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[6].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_fs2_state_machine: [cam_ctx_ops; 7] = unsafe { { let mut __init: [cam_ctx_ops; 7] = core::mem::zeroed();
__init[0].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_sof);
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[2].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_epoch);
__init[2].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[3].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req_in_bubble);
__init[3].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[4].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[6].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_rdi_only_activated_state_machine_irq: [cam_isp_ctx_irq_ops; 7] = unsafe { { let mut __init: [cam_isp_ctx_irq_ops; 7] = core::mem::zeroed();
__init[0].irq_ops[0] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[1] = Some(__cam_isp_ctx_rdi_only_sof_in_top_state);
__init[0].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_sof);
__init[0].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[0].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[0].irq_ops[5] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[1].irq_ops[1] = Some(__cam_isp_ctx_rdi_only_sof_in_applied_state);
__init[1].irq_ops[2] = Some(__cam_isp_ctx_reg_upd_in_applied_state);
__init[1].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[1].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_applied);
__init[2].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[2].irq_ops[1] = Some(__cam_isp_ctx_rdi_only_sof_in_top_state);
__init[2].irq_ops[2] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[2].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[2].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[2].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_epoch);
__init[3].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[3].irq_ops[1] = Some(__cam_isp_ctx_rdi_only_sof_in_bubble_state);
__init[3].irq_ops[2] = Some(__cam_isp_ctx_rdi_only_reg_upd_in_bubble_state);
__init[3].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[3].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[3].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble);
__init[4].irq_ops[0] = Some(__cam_isp_ctx_handle_error);
__init[4].irq_ops[1] = Some(__cam_isp_ctx_rdi_only_sof_in_bubble_applied);
__init[4].irq_ops[2] = Some(__cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state);
__init[4].irq_ops[3] = (Option::<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>::None);
__init[4].irq_ops[4] = Some(__cam_isp_ctx_notify_eof_in_activated_state);
__init[4].irq_ops[5] = Some(__cam_isp_ctx_buf_done_in_bubble_applied);
__init } };
    pub static mut cam_isp_ctx_rdi_only_activated_state_machine: [cam_ctx_ops; 7] = unsafe { { let mut __init: [cam_ctx_ops; 7] = core::mem::zeroed();
__init[0].crm_ops.apply_req = Some(__cam_isp_ctx_rdi_only_apply_req_top_state);
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[2].crm_ops.apply_req = Some(__cam_isp_ctx_rdi_only_apply_req_top_state);
__init[2].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[3].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[4].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[5].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[6].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init } };
    pub static mut cam_isp_ctx_top_state_machine: [cam_ctx_ops; 6] = unsafe { { let mut __init: [cam_ctx_ops; 6] = core::mem::zeroed();
__init[0].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[1].ioctl_ops.acquire_dev = Some(__cam_isp_ctx_acquire_dev_in_available);
__init[1].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[2].ioctl_ops.acquire_hw = Some(__cam_isp_ctx_acquire_hw_in_acquired);
__init[2].ioctl_ops.release_dev = Some(__cam_isp_ctx_release_dev_in_top_state);
__init[2].ioctl_ops.config_dev = Some(__cam_isp_ctx_config_dev_in_acquired);
__init[2].ioctl_ops.flush_dev = Some(__cam_isp_ctx_flush_dev_in_top_state);
__init[2].ioctl_ops.release_hw = Some(__cam_isp_ctx_release_hw_in_top_state);
__init[2].crm_ops.link = Some(__cam_isp_ctx_link_in_acquired);
__init[2].crm_ops.unlink = Some(__cam_isp_ctx_unlink_in_acquired);
__init[2].crm_ops.get_dev_info = Some(__cam_isp_ctx_get_dev_info_in_acquired);
__init[2].crm_ops.process_evt = Some(__cam_isp_ctx_process_evt);
__init[2].crm_ops.flush_req = Some(__cam_isp_ctx_flush_req_in_top_state);
__init[2].crm_ops.dump_req = Some(__cam_isp_ctx_dump_in_top_state);
__init[2].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[2].pagefault_ops = Some(cam_isp_context_dump_requests);
__init[2].dumpinfo_ops = Some(cam_isp_context_info_dump);
__init[2].evt_inject_ops = Some(cam_isp_context_inject_evt);
__init[3].ioctl_ops.start_dev = Some(__cam_isp_ctx_start_dev_in_ready);
__init[3].ioctl_ops.release_dev = Some(__cam_isp_ctx_release_dev_in_top_state);
__init[3].ioctl_ops.config_dev = Some(__cam_isp_ctx_config_dev_in_top_state);
__init[3].ioctl_ops.flush_dev = Some(__cam_isp_ctx_flush_dev_in_top_state);
__init[3].ioctl_ops.release_hw = Some(__cam_isp_ctx_release_hw_in_top_state);
__init[3].crm_ops.unlink = Some(__cam_isp_ctx_unlink_in_ready);
__init[3].crm_ops.flush_req = Some(__cam_isp_ctx_flush_req_in_ready);
__init[3].crm_ops.dump_req = Some(__cam_isp_ctx_dump_in_top_state);
__init[3].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[3].pagefault_ops = Some(cam_isp_context_dump_requests);
__init[3].dumpinfo_ops = Some(cam_isp_context_info_dump);
__init[3].evt_inject_ops = Some(cam_isp_context_inject_evt);
__init[4].ioctl_ops.stop_dev = Some(__cam_isp_ctx_stop_dev_in_activated);
__init[4].ioctl_ops.release_dev = Some(__cam_isp_ctx_release_dev_in_activated);
__init[4].ioctl_ops.config_dev = Some(__cam_isp_ctx_config_dev_in_flushed);
__init[4].ioctl_ops.release_hw = Some(__cam_isp_ctx_release_hw_in_activated);
__init[4].crm_ops.unlink = Some(__cam_isp_ctx_unlink_in_ready);
__init[4].crm_ops.process_evt = Some(__cam_isp_ctx_process_evt);
__init[4].crm_ops.flush_req = Some(__cam_isp_ctx_flush_req_in_flushed_state);
__init[4].irq_ops = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
__init[4].pagefault_ops = Some(cam_isp_context_dump_requests);
__init[4].dumpinfo_ops = Some(cam_isp_context_info_dump);
__init[4].evt_inject_ops = Some(cam_isp_context_inject_evt);
__init[4].msg_cb_ops = Some(cam_isp_context_handle_message);
__init[5].ioctl_ops.stop_dev = Some(__cam_isp_ctx_stop_dev_in_activated);
__init[5].ioctl_ops.release_dev = Some(__cam_isp_ctx_release_dev_in_activated);
__init[5].ioctl_ops.config_dev = Some(__cam_isp_ctx_config_dev_in_top_state);
__init[5].ioctl_ops.flush_dev = Some(__cam_isp_ctx_flush_dev_in_top_state);
__init[5].ioctl_ops.release_hw = Some(__cam_isp_ctx_release_hw_in_activated);
__init[5].crm_ops.unlink = Some(__cam_isp_ctx_unlink_in_activated);
__init[5].crm_ops.apply_req = Some(__cam_isp_ctx_apply_req);
__init[5].crm_ops.notify_frame_skip = Some(__cam_isp_ctx_apply_default_settings);
__init[5].crm_ops.flush_req = Some(__cam_isp_ctx_flush_req_in_top_state);
__init[5].crm_ops.process_evt = Some(__cam_isp_ctx_process_evt);
__init[5].crm_ops.dump_req = Some(__cam_isp_ctx_dump_in_top_state);
__init[5].irq_ops = Some(__cam_isp_ctx_handle_irq_in_activated);
__init[5].pagefault_ops = Some(cam_isp_context_dump_requests);
__init[5].dumpinfo_ops = Some(cam_isp_context_info_dump);
__init[5].recovery_ops = Some(cam_isp_context_hw_recovery);
__init[5].evt_inject_ops = Some(cam_isp_context_inject_evt);
__init[5].msg_cb_ops = Some(cam_isp_context_handle_message);
__init } };
}
use __globals::frame_interval_para;
use __globals::__param_str_frame_interval_para;
use __globals::__param_frame_interval_para;
use __globals::isp_dev_name;
use __globals::isp_ctx_debug;
use __globals::cam_isp_ctx_activated_state_machine_irq;
use __globals::cam_isp_ctx_fs2_state_machine_irq;
use __globals::cam_isp_ctx_offline_state_machine_irq;
use __globals::cam_isp_ctx_activated_state_machine;
use __globals::cam_isp_ctx_fs2_state_machine;
use __globals::cam_isp_ctx_rdi_only_activated_state_machine_irq;
use __globals::cam_isp_ctx_rdi_only_activated_state_machine;
use __globals::cam_isp_ctx_top_state_machine;

// source line 78
unsafe extern "C" fn __cam_isp_evt_val_to_type(mut evt_id: u32) -> *const u8 {
    match ((evt_id) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SUBMIT\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"APPLY\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EPOCH\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"RUP\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"BUFDONE\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"SHUTTER_NOTIFICATION\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"CAM_ISP_EVENT_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 99
unsafe extern "C" fn __cam_isp_ctx_update_event_record(mut ctx_isp: *mut cam_isp_context, mut event: u32, mut req: *mut cam_ctx_request, mut event_data: *mut core::ffi::c_void) {
    let mut iterator: i32 = (0 as i32);
    let mut cur_time: i64 = 0 as i64;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    if (!(!(ctx_isp).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_update_event_record\0".as_ptr()) as *const u8), (110 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return;
    }
    match ((event) as i128) {
        2 | 3 | 4 | 5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 | 1 => '__kf_sw_1: {
            if (!(!(req).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_update_event_record\0".as_ptr()) as *const u8), (122 as i32), ((b"Invalid arg for event %d\0".as_ptr()) as *const u8), event);
 };
                return;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((event) as isize))) as *mut atomic64_t))) as u64), (((8 as i32)) as u32), (((((&raw mut (iterator))) as *mut i32)) as *mut u32));
    cur_time = ktime_get();
    if !(req).is_null() {
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        ((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).req_id = (*(req)).request_id;
        (*((((&raw mut (*(req_isp)).event_timestamp)) as *mut i64)).wrapping_offset((event) as isize)) = cur_time;
    } else {
        ((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).req_id = (0 as u64);
    }
    ((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).timestamp = cur_time;
    if ((event_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        return;
    }
    ((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event_type = ((event) as i32);
    if ((event) == ((((5 as i32)) as u32))) {
        ((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).req_id = (*(((event_data) as *mut shutter_event))).req_id;
        ((((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event).shutter_event).req_id = (*(((event_data) as *mut shutter_event))).req_id;
        ((((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event).shutter_event).status = (*(((event_data) as *mut shutter_event))).status;
        ((((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event).shutter_event).frame_id = (*(((event_data) as *mut shutter_event))).frame_id;
        ((((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event).shutter_event).boot_ts = (*(((event_data) as *mut shutter_event))).boot_ts;
        ((((*((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((event) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((iterator) as isize))).event).shutter_event).sof_ts = (*(((event_data) as *mut shutter_event))).sof_ts;
    }
}

// source line 163
unsafe extern "C" fn __cam_isp_ctx_handle_sof_freeze_evt(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    __cam_isp_ctx_print_event_record(ctx_isp);
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (hw_cmd_args).cmd_type = (0 as u32);
    (isp_hw_cmd_args).cmd_type = (((3 as i32)) as u32);
    ((isp_hw_cmd_args).u).sof_irq_enable = (((1 as i32)) as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    (*(ctx_isp)).sof_dbg_irq_en = ((1 as i32)) != 0;
    return rc;
}

// source line 186
unsafe extern "C" fn cam_isp_ctx_user_dump_events(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut record: *mut cam_isp_context_event_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_event_record);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    record = ((dump_struct) as *mut cam_isp_context_event_record);
    addr = ((addr_ptr) as *mut u64);
    ts = ns_to_timespec64((*(record)).timestamp);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(record)).req_id;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((ts).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    return ((addr) as *mut core::ffi::c_void);
}

// source line 204
unsafe extern "C" fn __cam_isp_ctx_print_event_record(mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut index: i32 = 0 as i32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut state_head: u64 = 0 as u64;
    let mut record: *mut cam_isp_context_event_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_event_record);
    let mut len: u32 = 0 as u32;
    let mut buf: [u8; 1000] = core::mem::zeroed::<[u8; 1000]>();
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            state_head = ((atomic64_read((((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t)) as *const atomic64_t))) as u64);
            if ((state_head) == (((((1 as i32)).wrapping_neg()) as u64))) {
                return (0 as i32);
            } else {
                if ((state_head) < ((((8 as i32)) as u64))) {
                    num_entries = ((((state_head).wrapping_add((((1 as i32)) as u64)))) as u32);
                    oldest_entry = (0 as u32);
                } else {
                    num_entries = (((8 as i32)) as u32);
                    div_u64_rem(((state_head).wrapping_add((((1 as i32)) as u64))), (((8 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
                }
            }
            index = ((oldest_entry) as i32);
            len = (0 as u32);
            memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((1000 as i32)) as u64));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (num_entries))) { break '__kf_loop_2; }
                    record = (((((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((i) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((index) as isize))) as *mut cam_isp_context_event_record);
                    ts = ns_to_timespec64((*(record)).timestamp);
                    if ((len) >= ((((1000 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_print_event_record\0".as_ptr()) as *const u8), (238 as i32), ((b"Overshooting buffer length %llu\0".as_ptr()) as *const u8), len);
 };
                        break '__kf_loop_2;
                    }
                    if (((*(record)).event_type) != ((5 as i32))) {
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1000 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%llu[%lld:%06ld] \0".as_ptr()) as *const u8), (*(record)).req_id, (ts).tv_sec, { let __a: i64 = (ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) as u32)); len = __nv; __nv };
                    } else {
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((1000 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%llu[%lld:%06ld] [%d %lld %llu %llu] | \0".as_ptr()) as *const u8), (*(record)).req_id, (ts).tv_sec, { let __a: i64 = (ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((*(record)).event).shutter_event).status, (((*(record)).event).shutter_event).frame_id, (((*(record)).event).shutter_event).sof_ts, (((*(record)).event).shutter_event).boot_ts)) as u32)); len = __nv; __nv };
                    }
                    index = { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
                }
            }
            if (len) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_print_event_record\0".as_ptr()) as *const u8), (263 as i32), ((b"Ctx:%d %s: %s\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, __cam_isp_evt_val_to_type(((i) as u32)), (((&raw mut (buf))) as *mut u8));
 };
            }
        }
    }
    return rc;
}

// source line 268
unsafe extern "C" fn __cam_isp_ctx_dump_event_record(mut ctx_isp: *mut cam_isp_context, mut dump_args: *mut cam_common_hw_dump_args) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut index: i32 = 0 as i32;
    let mut remain_len: u64 = 0 as u64;
    let mut oldest_entry: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut min_len: u32 = 0 as u32;
    let mut state_head: u64 = 0 as u64;
    let mut record: *mut cam_isp_context_event_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_event_record);
    if (((!(!(dump_args).is_null()))) || ((!(!(ctx_isp).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_event_record\0".as_ptr()) as *const u8), (282 as i32), ((b"Invalid args %pK %pK\0".as_ptr()) as *const u8), dump_args, ctx_isp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            state_head = ((atomic64_read((((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t)) as *const atomic64_t))) as u64);
            if ((state_head) == (((((1 as i32)).wrapping_neg()) as u64))) {
                return (0 as i32);
            } else {
                if ((state_head) < ((((8 as i32)) as u64))) {
                    num_entries = ((((state_head).wrapping_add((((1 as i32)) as u64)))) as u32);
                    oldest_entry = (0 as u32);
                } else {
                    num_entries = (((8 as i32)) as u32);
                    div_u64_rem(((state_head).wrapping_add((((1 as i32)) as u64))), (((8 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
                }
            }
            index = ((oldest_entry) as i32);
            if (((*(dump_args)).buf_len) <= ((*(dump_args)).offset)) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_event_record\0".as_ptr()) as *const u8), (304 as i32), ((b"Dump buffer overshoot len %zu offset %zu\0".as_ptr()) as *const u8), (*(dump_args)).buf_len, (*(dump_args)).offset);
 };
                return ((28 as i32)).wrapping_neg();
            }
            min_len = (((((168 as u64)).wrapping_mul(((num_entries) as u64)))) as u32);
            remain_len = (((*(dump_args)).buf_len).wrapping_sub((*(dump_args)).offset));
            if ((remain_len) < (((min_len) as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_event_record\0".as_ptr()) as *const u8), (315 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
                return ((28 as i32)).wrapping_neg();
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (num_entries))) { break '__kf_loop_2; }
                    record = (((((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((i) as isize))) as *mut cam_isp_context_event_record)).wrapping_offset((index) as isize))) as *mut cam_isp_context_event_record);
                    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_events), ((record) as *mut core::ffi::c_void), (8u64), ((b"ISP_EVT_%s:\0".as_ptr()) as *const u8), __cam_isp_evt_val_to_type(((i) as u32)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_event_record\0".as_ptr()) as *const u8), (327 as i32), ((b"CAM_ISP_CONTEXT DUMP_EVENT_RECORD: Dump failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                    index = { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
                }
            }
        }
    }
    return rc;
}

// source line 337
unsafe extern "C" fn __cam_isp_ctx_req_mini_dump(mut req: *mut cam_ctx_request, mut start_addr: *mut u8, mut end_addr: *mut u8, mut bytes_updated: *mut u64) {
    let mut req_md: *mut cam_isp_ctx_req_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req_mini_dump);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut bytes_required: u64 = (0 as u64);
    bytes_required = (48u64);
    (*(bytes_updated)) = (0 as u64);
    if (((start_addr).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
        return;
    }
    req_md = ((start_addr) as *mut cam_isp_ctx_req_mini_dump);
    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    (*(req_md)).num_acked = (((*(req_isp)).num_acked) as u8);
    (*(req_md)).num_deferred_acks = (((*(req_isp)).num_deferred_acks) as u8);
    (*(req_md)).bubble_report = ((*(req_isp)).bubble_report) != 0;
    (*(req_md)).bubble_detected = (*(req_isp)).bubble_detected;
    (*(req_md)).reapply_type = (*(req_isp)).reapply_type;
    (*(req_md)).request_id = (*(req)).request_id;
    { let __lp = (bytes_updated) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(bytes_required); *__lp = __nv; __nv };
    if ((*(req_isp)).num_fence_map_out) != 0 {
        bytes_required = (((48u64)).wrapping_mul((((*(req_isp)).num_fence_map_out) as u64)));
        if ((((start_addr).wrapping_offset(((*(bytes_updated))) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
            return;
        }
        (*(req_md)).map_out = (((start_addr).wrapping_offset(((*(bytes_updated))) as isize)) as *mut cam_hw_fence_map_entry);
        memcpy((((*(req_md)).map_out) as *mut core::ffi::c_void), (((*(req_isp)).fence_map_out) as *const core::ffi::c_void), bytes_required);
        (*(req_md)).num_fence_map_out = (((*(req_isp)).num_fence_map_out) as u8);
        { let __lp = (bytes_updated) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(bytes_required); *__lp = __nv; __nv };
    }
    if ((*(req_isp)).num_fence_map_in) != 0 {
        bytes_required = (((48u64)).wrapping_mul((((*(req_isp)).num_fence_map_in) as u64)));
        if ((((start_addr).wrapping_offset(((*(bytes_updated))) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
            return;
        }
        (*(req_md)).map_in = (((start_addr).wrapping_offset(((*(bytes_updated))) as isize)) as *mut cam_hw_fence_map_entry);
        memcpy((((*(req_md)).map_in) as *mut core::ffi::c_void), (((*(req_isp)).fence_map_in) as *const core::ffi::c_void), bytes_required);
        (*(req_md)).num_fence_map_in = (((*(req_isp)).num_fence_map_in) as u8);
        { let __lp = (bytes_updated) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(bytes_required); *__lp = __nv; __nv };
    }
    packet = ((*(req_isp)).hw_update_data).packet;
    if ((!(packet).is_null()) && (((*(packet)).num_io_configs) != 0)) {
        bytes_required = (((((*(packet)).num_io_configs) as u64)).wrapping_mul((256u64)));
        if ((((start_addr).wrapping_offset(((*(bytes_updated))) as isize)).wrapping_offset((bytes_required) as isize)) > (end_addr)) {
            return;
        }
        io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
        (*(req_md)).io_cfg = (((start_addr).wrapping_offset(((*(bytes_updated))) as isize)) as *mut cam_buf_io_cfg);
        memcpy((((*(req_md)).io_cfg) as *mut core::ffi::c_void), ((io_cfg) as *const core::ffi::c_void), bytes_required);
        { let __lp = (bytes_updated) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(bytes_required); *__lp = __nv; __nv };
        (*(req_md)).num_io_cfg = (((*(packet)).num_io_configs) as u8);
    }
}

// source line 403
unsafe extern "C" fn __cam_isp_ctx_minidump_cb(mut r#priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut md: *mut cam_isp_ctx_mini_dump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_mini_dump_info);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut dump_args: *mut cam_hw_mini_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mini_dump_args);
    let mut start_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut total_bytes: u64 = 0 as u64;
    let mut bytes_updated: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    '__lbl_end: {
        total_bytes = (0 as u64);
        bytes_updated = (0 as u64);
        if (((!(!(r#priv).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_minidump_cb\0".as_ptr()) as *const u8), (417 as i32), ((b"invalid params\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        dump_args = ((args) as *mut cam_hw_mini_dump_args);
        if (((*(dump_args)).len) < ((3192u64))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_minidump_cb\0".as_ptr()) as *const u8), (425 as i32), ((b"In sufficient size received %lu required size: %zu\0".as_ptr()) as *const u8), (*(dump_args)).len, (3192u64));
 };
            return (0 as i32);
        }
        ctx = ((r#priv) as *mut cam_context);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        start_addr = (((*(dump_args)).start_addr) as *mut u8);
        end_addr = (start_addr).wrapping_offset(((*(dump_args)).len) as isize);
        md = (((*(dump_args)).start_addr) as *mut cam_isp_ctx_mini_dump_info);
        (*(md)).sof_timestamp_val = (*(ctx_isp)).sof_timestamp_val;
        (*(md)).boot_timestamp = (*(ctx_isp)).boot_timestamp;
        (*(md)).last_sof_timestamp = (*(ctx_isp)).last_sof_timestamp;
        (*(md)).init_timestamp = (((*(ctx_isp)).init_timestamp) as u64);
        (*(md)).frame_id = (((*(ctx_isp)).frame_id) as i64);
        (*(md)).reported_req_id = (*(ctx_isp)).reported_req_id;
        (*(md)).last_applied_req_id = (*(ctx_isp)).last_applied_req_id;
        (*(md)).last_bufdone_err_apply_req_id = (*(ctx_isp)).last_bufdone_err_apply_req_id;
        (*(md)).frame_id_meta = (*(ctx_isp)).frame_id_meta;
        (*(md)).substate_activated = (((*(ctx_isp)).substate_activated) as u8);
        (*(md)).ctx_id = (((*(ctx)).ctx_id) as u8);
        (*(md)).subscribe_event = (((*(ctx_isp)).subscribe_event) as u8);
        (*(md)).bubble_frame_cnt = (((*(ctx_isp)).bubble_frame_cnt) as u8);
        (*(md)).isp_device_type = (((*(ctx_isp)).isp_device_type) as u8);
        (*(md)).active_req_cnt = (((*(ctx_isp)).active_req_cnt) as u8);
        (*(md)).trigger_id = (((*(ctx_isp)).trigger_id) as u8);
        (*(md)).rdi_only_context = (*(ctx_isp)).rdi_only_context;
        (*(md)).offline_context = (*(ctx_isp)).offline_context;
        (*(md)).hw_acquired = (*(ctx_isp)).hw_acquired;
        (*(md)).init_received = (*(ctx_isp)).init_received;
        (*(md)).split_acquire = (*(ctx_isp)).split_acquire;
        (*(md)).use_frame_header_ts = (*(ctx_isp)).use_frame_header_ts;
        (*(md)).support_consumed_addr = (*(ctx_isp)).support_consumed_addr;
        (*(md)).use_default_apply = (*(ctx_isp)).use_default_apply;
        (*(md)).apply_in_progress = (atomic_read((((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0;
        (*(md)).process_bubble = ((atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) as u8);
        (*(md)).rxd_epoch = ((atomic_read((((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t)) as *const atomic_t))) as u8);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                memcpy((((((((((&raw mut (*(md)).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((i) as isize))) as *mut cam_isp_context_event_record)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record)) as *mut [cam_isp_context_event_record; 8])).wrapping_offset((i) as isize))) as *mut cam_isp_context_event_record)) as *const core::ffi::c_void), (512 as u64));
            }
        }
        { let __old = total_bytes; let __nv = __old.wrapping_add((3192u64)); total_bytes = __nv; __nv };
        if (((start_addr).wrapping_offset((total_bytes) as isize)) >= (end_addr)) {
            break '__lbl_end;
        }
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).active_list = (((start_addr).wrapping_offset((total_bytes) as isize)) as *mut cam_isp_ctx_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    bytes_updated = (0 as u64);
                    __cam_isp_ctx_req_mini_dump(req, (((((((*(md)).active_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).active_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_isp_ctx_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    { let __old = total_bytes; let __nv = __old.wrapping_add(bytes_updated); total_bytes = __nv; __nv };
                    if (((start_addr).wrapping_offset((total_bytes) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).wait_list = (((start_addr).wrapping_offset((total_bytes) as isize)) as *mut cam_isp_ctx_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    bytes_updated = (0 as u64);
                    __cam_isp_ctx_req_mini_dump(req, (((((((*(md)).wait_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).wait_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_isp_ctx_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    { let __old = total_bytes; let __nv = __old.wrapping_add(bytes_updated); total_bytes = __nv; __nv };
                    if (((start_addr).wrapping_offset((total_bytes) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (*(md)).pending_list = (((start_addr).wrapping_offset((total_bytes) as isize)) as *mut cam_isp_ctx_req_mini_dump);
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                    bytes_updated = (0 as u64);
                    __cam_isp_ctx_req_mini_dump(req, (((((((*(md)).pending_list).wrapping_offset(({ let __lp = ((&raw mut (*(md)).pending_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut cam_isp_ctx_req_mini_dump)) as *mut u8), end_addr, (((&raw mut (bytes_updated))) as *mut u64));
                    { let __old = total_bytes; let __nv = __old.wrapping_add(bytes_updated); total_bytes = __nv; __nv };
                    if (((start_addr).wrapping_offset((total_bytes) as isize)) >= (end_addr)) {
                        break '__lbl_end;
                    }
                }
            }
        }
    } // label: end
    (*(dump_args)).bytes_written = total_bytes;
    return (0 as i32);
    0 as i32
}

// source line 520
unsafe extern "C" fn __cam_isp_ctx_update_state_monitor_array(mut ctx_isp: *mut cam_isp_context, mut trigger_type: u32, mut req_id: u64) {
    let mut iterator: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t))) as u64), (((84 as i32)) as u32), (((((&raw mut (iterator))) as *mut i32)) as *mut u32));
    ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).curr_state = (*(ctx_isp)).substate_activated;
    ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).frame_id = (((*(ctx_isp)).frame_id) as i64);
    ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).trigger = trigger_type;
    ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).req_id = req_id;
    if ((trigger_type) == ((((11 as i32)) as u32))) {
        ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).evt_time_stamp = (*(ctx)).cdm_done_ts;
    } else {
        ktime_get_clocktai_ts64((((&raw mut ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((iterator) as isize))).evt_time_stamp)) as *mut timespec64));
    }
}

// source line 548
unsafe extern "C" fn __cam_isp_ctx_update_frame_timing_record(mut hw_evt: u32, mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut index: u32 = (0 as u32);
    if ((hw_evt) == ((((1 as i32)) as u32))) {
        div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t))) as u64), (((5 as i32)) as u32), (((&raw mut (index))) as *mut u32));
    } else {
        div_u64_rem(((atomic64_read((((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64), (((5 as i32)) as u32), (((&raw mut (index))) as *mut u32));
    }
    match ((hw_evt) as i128) {
        1 => '__kf_sw_1: {
            ktime_get_boottime_ts64((((&raw mut ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).sof_ts)) as *mut timespec64));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ktime_get_boottime_ts64((((&raw mut ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).eof_ts)) as *mut timespec64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ktime_get_boottime_ts64((((&raw mut ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).epoch_ts)) as *mut timespec64));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ktime_get_boottime_ts64((((&raw mut ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).secondary_sof_ts)) as *mut timespec64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 581
unsafe extern "C" fn __cam_isp_ctx_dump_frame_timing_record(mut ctx_isp: *mut cam_isp_context) {
    let mut i: i32 = (0 as i32);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    state_head = atomic64_read((((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        return;
    }
    if ((state_head) < ((((5 as i32)) as i64))) {
        num_entries = ((((state_head).wrapping_add((((1 as i32)) as i64)))) as u32);
        oldest_entry = (0 as u32);
    } else {
        num_entries = (((5 as i32)) as u32);
        div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((5 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
    }
    index = oldest_entry;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_dump_frame_timing_record\0".as_ptr()) as *const u8), (615 as i32), ((b"Index: %u SOF_TS: %llu.%llu EPOCH_TS: %llu.%llu EOF_TS: %llu.%llu SEC_SOF: %llu.%llu\0".as_ptr()) as *const u8), index, (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).sof_ts).tv_sec, { let __a: i64 = (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).sof_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).epoch_ts).tv_sec, { let __a: i64 = (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).epoch_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).eof_ts).tv_sec, { let __a: i64 = (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).eof_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).secondary_sof_ts).tv_sec, { let __a: i64 = (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor)) as *mut cam_isp_context_frame_timing_record)).wrapping_offset((index) as isize))).secondary_sof_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 621
unsafe extern "C" fn __cam_isp_ctx_substate_val_to_type(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SOF\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"APPLIED\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EPOCH\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"BUBBLE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"BUBBLE_APPLIED\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"HW_ERROR\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"HALT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 644
unsafe extern "C" fn __cam_isp_hw_evt_val_to_type(mut evt_id: u32) -> *const u8 {
    match ((evt_id) as i128) {
        0 => '__kf_sw_1: {
            return ((b"ERROR\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"APPLIED\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"SOF\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"REG_UPDATE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"EPOCH\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"EOF\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"CDM_DONE\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DONE\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"FLUSH\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"SEC_EVT_SOF\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"SEC_EVT_EPOCH\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"OUT_OF_SYNC_FRAME_DROP\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"CAM_ISP_EVENT_INVALID\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 677
unsafe extern "C" fn __cam_isp_ctx_dump_state_monitor_array(mut ctx_isp: *mut cam_isp_context) {
    let mut i: i32 = (0 as i32);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut ts: tm = core::mem::zeroed::<tm>();
    state_head = atomic64_read((((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        return;
    }
    if ((state_head) < ((((84 as i32)) as i64))) {
        num_entries = ((((state_head).wrapping_add((((1 as i32)) as i64)))) as u32);
        oldest_entry = (0 as u32);
    } else {
        num_entries = (((84 as i32)) as u32);
        div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((84 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
    }
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_state_monitor_array\0".as_ptr()) as *const u8), (700 as i32), ((b"Dumping state information for preceding requests\0".as_ptr()) as *const u8));
 };
    index = oldest_entry;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            time64_to_tm((((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).evt_time_stamp).tv_sec, (0 as i32), (((&raw mut (ts))) as *mut tm));
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_state_monitor_array\0".as_ptr()) as *const u8), (718 as i32), ((b"Idx[%d] time[%d-%d %d:%d:%d.%lld]:Substate[%s] Frame[%lld] Req[%llu] evt[%s] at time[%llu: %09llu]\0".as_ptr()) as *const u8), index, (((ts).tm_mon).wrapping_add((1 as i32))), (ts).tm_mday, (ts).tm_hour, (ts).tm_min, (ts).tm_sec, { let __a: i64 = (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).evt_time_stamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, __cam_isp_ctx_substate_val_to_type(((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).curr_state), ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).frame_id, ((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).req_id, __cam_isp_hw_evt_val_to_type(((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).trigger), (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).evt_time_stamp).tv_sec, (((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).evt_time_stamp).tv_nsec);
 };
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((84 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 724
unsafe extern "C" fn cam_isp_ctx_user_dump_state_monitor_array_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut evt: *mut cam_isp_context_state_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_state_monitor);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    evt = ((dump_struct) as *mut cam_isp_context_state_monitor);
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(evt)).evt_time_stamp).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = ((*(evt)).evt_time_stamp).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(evt)).frame_id) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(evt)).req_id;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 741
unsafe extern "C" fn __cam_isp_ctx_user_dump_state_monitor_array(mut ctx_isp: *mut cam_isp_context, mut dump_args: *mut cam_common_hw_dump_args) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut index: i32 = 0 as i32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut state_head: u64 = (0 as u64);
    if (((!(!(dump_args).is_null()))) || ((!(!(ctx_isp).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_user_dump_state_monitor_array\0".as_ptr()) as *const u8), (753 as i32), ((b"Invalid args %pK %pK\0".as_ptr()) as *const u8), dump_args, ctx_isp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    state_head = ((atomic64_read((((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as u64))) {
        return (0 as i32);
    } else {
        if ((state_head) < ((((84 as i32)) as u64))) {
            num_entries = ((state_head) as u32);
            oldest_entry = (0 as u32);
        } else {
            num_entries = (((84 as i32)) as u32);
            div_u64_rem(((state_head).wrapping_add((((1 as i32)) as u64))), (((84 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_user_dump_state_monitor_array\0".as_ptr()) as *const u8), (770 as i32), ((b"Dumping state information for preceding requests\0".as_ptr()) as *const u8));
 };
    index = ((oldest_entry) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_state_monitor_array_info), (((((((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))) as *mut cam_isp_context_state_monitor)) as *mut core::ffi::c_void), (8u64), ((b"ISP_STATE_MONITOR.%s.%s:\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type(((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).curr_state), __cam_isp_hw_evt_val_to_type(((*((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((index) as isize))).trigger));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_user_dump_state_monitor_array\0".as_ptr()) as *const u8), (785 as i32), ((b"CAM ISP CONTEXT: Event record dump failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            index = { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (84 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    return rc;
}

// source line 795
unsafe extern "C" fn cam_isp_context_info_dump(mut context: *mut core::ffi::c_void, mut id: u32) -> i32 {
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    match ((id) as i128) {
        1 => '__kf_sw_1: {
            {
                cam_context_dump_hw_acq_info(ctx);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_context_info_dump\0".as_ptr()) as *const u8), (807 as i32), ((b"DUMP id not valid %u, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 814
unsafe extern "C" fn __cam_isp_ctx_crm_trigger_point_to_string(mut trigger_point: i32) -> *const u8 {
    match ((trigger_point) as i128) {
        1 => '__kf_sw_1: {
            return ((b"SOF\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"EOF\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 827
unsafe extern "C" fn __cam_isp_ctx_notify_trigger_util(mut trigger_type: i32, mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut notify: cam_req_mgr_trigger_notify = core::mem::zeroed::<cam_req_mgr_trigger_notify>();
    if (!(((((*(ctx_isp)).subscribe_event) & (((trigger_type) as u32)))) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_trigger_util\0".as_ptr()) as *const u8), (840 as i32), ((b"%s trigger point not subscribed for in mask: %u in ctx: %u on link: 0x%x last_bufdone: %lld\0".as_ptr()) as *const u8), __cam_isp_ctx_crm_trigger_point_to_string(trigger_type), (*(ctx_isp)).subscribe_event, (*(ctx)).ctx_id, (*(ctx)).link_hdl, ((*(ctx_isp)).req_info).last_bufdone_req_id);
 };
}
 };
        return (0 as i32);
    }
    if (atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_trigger_util\0".as_ptr()) as *const u8), (849 as i32), ((b"Internal recovery in progress skip notifying %s trigger point in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_crm_trigger_point_to_string(trigger_type), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        return (0 as i32);
    }
    (notify).link_hdl = (*(ctx)).link_hdl;
    (notify).dev_hdl = (*(ctx)).dev_hdl;
    (notify).frame_id = (((*(ctx_isp)).frame_id) as i64);
    (notify).trigger = ((trigger_type) as u32);
    (notify).req_id = ((((*(ctx_isp)).req_info).last_bufdone_req_id) as u64);
    (notify).sof_timestamp_val = (*(ctx_isp)).sof_timestamp_val;
    (notify).trigger_id = (*(ctx_isp)).trigger_id;
    (notify).boot_timestamp = (*(ctx_isp)).boot_timestamp;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_trigger_util\0".as_ptr()) as *const u8), (866 as i32), ((b"Notify CRM %s on frame: %llu ctx: %u link: 0x%x last_buf_done_req: %lld\0".as_ptr()) as *const u8), __cam_isp_ctx_crm_trigger_point_to_string(trigger_type), (*(ctx_isp)).frame_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, ((*(ctx_isp)).req_info).last_bufdone_req_id);
 };
}
 };
    rc = (((*((*(ctx)).ctx_crm_intf)).notify_trigger).unwrap_unchecked())((((&raw mut (notify))) as *mut cam_req_mgr_trigger_notify));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_notify_trigger_util\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_trigger_util\0".as_ptr()) as *const u8), (874 as i32), ((b"Failed to notify CRM %s on frame: %llu ctx: %u link: 0x%x last_buf_done_req: %lld rc: %d\0".as_ptr()) as *const u8), __cam_isp_ctx_crm_trigger_point_to_string(trigger_type), (*(ctx_isp)).frame_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, ((*(ctx_isp)).req_info).last_bufdone_req_id, rc);
 };
 };
    }
    return rc;
}

// source line 879
unsafe extern "C" fn __cam_isp_ctx_notify_v4l2_error_event(mut error_type: u32, mut error_code: u32, mut error_request_id: u64, mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    (req_msg).session_hdl = (*(ctx)).session_hdl;
    (((req_msg).u).err_msg).device_hdl = (*(ctx)).dev_hdl;
    (((req_msg).u).err_msg).error_type = error_type;
    (((req_msg).u).err_msg).link_hdl = (*(ctx)).link_hdl;
    (((req_msg).u).err_msg).request_id = ((error_request_id) as u32);
    (((req_msg).u).err_msg).resource_size = (0 as u32);
    (((req_msg).u).err_msg).error_code = error_code;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_v4l2_error_event\0".as_ptr()) as *const u8), (896 as i32), ((b"v4l2 error event [type: %u code: %u] for req: %llu in ctx: %u on link: 0x%x notified successfully\0".as_ptr()) as *const u8), error_type, error_code, error_request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217728 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_v4l2_error_event\0".as_ptr()) as *const u8), (904 as i32), ((b"Notifying v4l2 error [type: %u code: %u] failed for req id:%llu in ctx %u on link: 0x%x\0".as_ptr()) as *const u8), error_type, error_code, error_request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 909
unsafe extern "C" fn __cam_isp_ctx_notify_error_util(mut trigger_type: u32, mut error: u32, mut req_id: u64, mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut notify: cam_req_mgr_error_notify = core::mem::zeroed::<cam_req_mgr_error_notify>();
    (notify).link_hdl = (*(ctx)).link_hdl;
    (notify).dev_hdl = (*(ctx)).dev_hdl;
    (notify).req_id = req_id;
    (notify).error = error;
    (notify).trigger = trigger_type;
    (notify).frame_id = (((*(ctx_isp)).frame_id) as i64);
    (notify).sof_timestamp_val = (*(ctx_isp)).sof_timestamp_val;
    if ((((error) == ((((1 as i32)) as u32)))) || (((error) == ((((7 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_notify_error_util\0".as_ptr()) as *const u8), (928 as i32), ((b"Notify CRM about bubble req: %llu frame: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), req_id, (*(ctx_isp)).frame_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_error_util\0".as_ptr()) as *const u8), (932 as i32), ((b"Notify CRM about fatal error: %u req: %llu frame: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), error, req_id, (*(ctx_isp)).frame_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    rc = (((*((*(ctx)).ctx_crm_intf)).notify_err).unwrap_unchecked())((((&raw mut (notify))) as *mut cam_req_mgr_error_notify));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_error_util\0".as_ptr()) as *const u8), (938 as i32), ((b"Failed to notify error: %u for req: %lu on ctx: %u in link: 0x%x\0".as_ptr()) as *const u8), error, req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 943
unsafe extern "C" fn __cam_isp_ctx_trigger_reg_dump(mut cmd: u32, mut ctx: *mut cam_context, mut hw_update_data: *mut cam_isp_prepare_hw_update_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    '__lbl_end: {
        rc = (0 as i32);
        (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
        (hw_cmd_args).cmd_type = cmd;
        ((hw_cmd_args).u).hw_update_data = hw_update_data;
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_trigger_reg_dump\0".as_ptr()) as *const u8), (958 as i32), ((b"Reg dump on error failed ctx: %u link: 0x%x rc: %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, rc);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_trigger_reg_dump\0".as_ptr()) as *const u8), (964 as i32), ((b"Reg dump type: %u successful in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), cmd, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 970
unsafe extern "C" fn __cam_isp_ctx_pause_crm_timer(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timer: cam_req_mgr_timer_notify = core::mem::zeroed::<cam_req_mgr_timer_notify>();
    '__lbl_end: {
        rc = ((22 as i32)).wrapping_neg();
        if (((!(!(ctx).is_null()))) || ((!(!((*(ctx)).ctx_crm_intf).is_null())))) {
            break '__lbl_end;
        }
        (timer).link_hdl = (*(ctx)).link_hdl;
        (timer).dev_hdl = (*(ctx)).dev_hdl;
        (timer).state = ((0 as i32)) != 0;
        rc = (((*((*(ctx)).ctx_crm_intf)).notify_timer).unwrap_unchecked())((((&raw mut (timer))) as *mut cam_req_mgr_timer_notify));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_pause_crm_timer\0".as_ptr()) as *const u8), (985 as i32), ((b"Failed to pause sof timer in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_pause_crm_timer\0".as_ptr()) as *const u8), (990 as i32), ((b"Notify CRM to pause timer for ctx: %u link: 0x%x success\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 996
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_update_sof_ts_util(mut sof_event_data: *mut cam_isp_hw_sof_event_data, mut ctx_isp: *mut cam_isp_context) {
    if (((*(ctx_isp)).sof_timestamp_val) == ((*(sof_event_data)).timestamp)) {
        return;
    }
    { let __lp = ((&raw mut (*(ctx_isp)).frame_id)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(ctx_isp)).sof_timestamp_val = (*(sof_event_data)).timestamp;
    (*(ctx_isp)).boot_timestamp = (*(sof_event_data)).boot_time;
}

// source line 1009
unsafe extern "C" fn cam_isp_ctx_dump_req(mut req_isp: *mut cam_isp_ctx_req, mut cpu_addr: u64, mut buf_len: u64, mut offset: *mut u64, mut dump_to_buff: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut len: u64 = (0 as u64);
    let mut buf_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut buf_start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut buf_end: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut remain_len: u64 = (0 as u64);
    let mut dump_info: cam_cdm_cmd_buf_dump_info = core::mem::zeroed::<cam_cdm_cmd_buf_dump_info>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req_isp)).num_cfg))) { break '__kf_loop_1; }
            rc = cam_packet_util_get_cmd_mem_addr(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle, (((&raw mut (buf_addr))) as *mut *mut u32), (((&raw mut (len))) as *mut u64));
            if (rc) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_isp_ctx_dump_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_isp_ctx_dump_req\0".as_ptr()) as *const u8), (1029 as i32), ((b"Failed to get_cmd_mem_addr, rc=%d\0".as_ptr()) as *const u8), rc);
 };
 };
            } else {
                if ((((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).offset) >= (((len) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_ctx_dump_req\0".as_ptr()) as *const u8), (1034 as i32), ((b"Invalid offset exp %u actual %u\0".as_ptr()) as *const u8), ((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).offset, ((len) as u32));
 };
                    cam_mem_put_cpu_buf(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle);
                    return ((22 as i32)).wrapping_neg();
                }
                remain_len = ((len).wrapping_sub(((((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).offset) as u64)));
                if ((((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).len) > (((remain_len) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_ctx_dump_req\0".as_ptr()) as *const u8), (1045 as i32), ((b"Invalid len exp %u remain_len %u\0".as_ptr()) as *const u8), ((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).len, ((remain_len) as u32));
 };
                    cam_mem_put_cpu_buf(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle);
                    return ((22 as i32)).wrapping_neg();
                }
                buf_start = (((((buf_addr) as *mut u8)).wrapping_offset((((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).offset) as isize)) as *mut u32);
                buf_end = ((((((buf_start) as *mut u8)).wrapping_offset((((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).len) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg())) as *mut u32);
                if dump_to_buff {
                    if (((((!((cpu_addr) != 0))) || ((!(!(offset).is_null()))))) || ((!((buf_len) != 0)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_ctx_dump_req\0".as_ptr()) as *const u8), (1057 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
                        cam_mem_put_cpu_buf(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle);
                        break '__kf_loop_1;
                    }
                    (dump_info).src_start = buf_start;
                    (dump_info).src_end = buf_end;
                    (dump_info).dst_start = cpu_addr;
                    (dump_info).dst_offset = (*(offset));
                    (dump_info).dst_max_size = buf_len;
                    rc = cam_cdm_util_dump_cmd_bufs_v2((((&raw mut (dump_info))) as *mut cam_cdm_cmd_buf_dump_info));
                    (*(offset)) = (dump_info).dst_offset;
                    if (rc) != 0 {
                        cam_mem_put_cpu_buf(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle);
                        return rc;
                    }
                } else {
                    cam_cdm_util_dump_cmd_buf(buf_start, buf_end);
                }
                cam_mem_put_cpu_buf(((*((*(req_isp)).cfg).wrapping_offset((i) as isize))).handle);
            }
        }
    }
    return rc;
}

// source line 1081
unsafe extern "C" fn __cam_isp_ctx_enqueue_request_in_order(mut ctx: *mut cam_context, mut req: *mut cam_ctx_request, mut lock: bool) -> i32 {
    let mut req_current: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_prev: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut temp_list: list_head = core::mem::zeroed::<list_head>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    INIT_LIST_HEAD((((&raw mut (temp_list))) as *mut list_head));
    if lock {
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    }
    if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
    } else {
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_current = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_current)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_prev = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_prev; req_current = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_prev)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_prev = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req_current)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(req)).request_id) < ((*(req_current)).request_id)) {
                    list_del_init((((&raw mut (*(req_current)).list)) as *mut list_head));
                    list_add((((&raw mut (*(req_current)).list)) as *mut list_head), (((&raw mut (temp_list))) as *mut list_head));
                    continue '__kf_loop_1;
                } else {
                    if (((*(req)).request_id) == ((*(req_current)).request_id)) {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_enqueue_request_in_order\0".as_ptr()) as *const u8), (1104 as i32), ((b"Received duplicated request %lld, ctx_idx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                }
                break '__kf_loop_1;
            }
        }
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
        if (!((list_empty((((((&raw mut (temp_list))) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (temp_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_current = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_current)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_prev = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_prev; req_current = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_prev)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_prev = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req_current)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (temp_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del_init((((&raw mut (*(req_current)).list)) as *mut list_head));
                    list_add_tail((((&raw mut (*(req_current)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                }
            }
        }
    }
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    __cam_isp_ctx_update_event_record(ctx_isp, (0 as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if lock {
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    }
    return (0 as i32);
}

// source line 1127
unsafe extern "C" fn __cam_isp_ctx_copy_fcg_ch_ctx(mut fcg_config_old: *mut cam_isp_fcg_config_internal, mut fcg_config_new: *mut cam_isp_fcg_config_internal) {
    let mut fcg_ch_ctx_old: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut fcg_ch_ctx_new: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    (*(fcg_config_new)).num_types = (*(fcg_config_old)).num_types;
    (*(fcg_config_new)).num_predictions = (*(fcg_config_old)).num_predictions;
    (*(fcg_config_new)).num_ch_ctx = (*(fcg_config_old)).num_ch_ctx;
    fcg_ch_ctx_new = (*(fcg_config_new)).ch_ctx_fcg_configs;
    fcg_ch_ctx_old = (*(fcg_config_old)).ch_ctx_fcg_configs;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fcg_config_new)).num_ch_ctx))) { break '__kf_loop_1; }
            ((*(fcg_ch_ctx_new).wrapping_offset((i) as isize))).fcg_ch_ctx_id = ((*(fcg_ch_ctx_old).wrapping_offset((i) as isize))).fcg_ch_ctx_id;
            ((*(fcg_ch_ctx_new).wrapping_offset((i) as isize))).fcg_enable_mask = ((*(fcg_ch_ctx_old).wrapping_offset((i) as isize))).fcg_enable_mask;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(fcg_config_new)).num_predictions))) { break '__kf_loop_2; }
                    memcpy((((((((*(fcg_ch_ctx_old)).predicted_fcg_configs).wrapping_offset((j) as isize))) as *mut cam_isp_predict_fcg_config_internal)) as *mut core::ffi::c_void), (((((((*(fcg_ch_ctx_new)).predicted_fcg_configs).wrapping_offset((j) as isize))) as *mut cam_isp_predict_fcg_config_internal)) as *const core::ffi::c_void), (24u64));
                }
            }
        }
    }
}

// source line 1154
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_copy_fcg_params(mut hw_update_data: *mut cam_isp_prepare_hw_update_data, mut req_isp_old: *mut cam_isp_ctx_req, mut req_isp_new: *mut cam_isp_ctx_req) {
    let mut fcg_info_new: *mut cam_isp_fcg_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_info);
    let mut fcg_info_old: *mut cam_isp_fcg_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_info);
    fcg_info_new = (((&raw mut (*(hw_update_data)).fcg_info)) as *mut cam_isp_fcg_config_info);
    fcg_info_old = (((&raw mut ((*(req_isp_old)).hw_update_data).fcg_info)) as *mut cam_isp_fcg_config_info);
    (*(fcg_info_old)).use_current_cfg = ((1 as i32)) != 0;
    if (*(fcg_info_new)).ife_fcg_online {
        (*(fcg_info_old)).ife_fcg_online = ((1 as i32)) != 0;
        (*(fcg_info_old)).ife_fcg_entry_idx = (((*(req_isp_old)).num_cfg).wrapping_add((*(fcg_info_new)).ife_fcg_entry_idx));
        __cam_isp_ctx_copy_fcg_ch_ctx((((&raw mut (*(fcg_info_old)).ife_fcg_config)) as *mut cam_isp_fcg_config_internal), (((&raw mut (*(fcg_info_new)).ife_fcg_config)) as *mut cam_isp_fcg_config_internal));
    }
    if (*(fcg_info_new)).sfe_fcg_online {
        (*(fcg_info_old)).sfe_fcg_online = ((1 as i32)) != 0;
        (*(fcg_info_old)).sfe_fcg_entry_idx = (((*(req_isp_old)).num_cfg).wrapping_add((*(fcg_info_new)).sfe_fcg_entry_idx));
        __cam_isp_ctx_copy_fcg_ch_ctx((((&raw mut (*(fcg_info_old)).sfe_fcg_config)) as *mut cam_isp_fcg_config_internal), (((&raw mut (*(fcg_info_new)).sfe_fcg_config)) as *mut cam_isp_fcg_config_internal));
    }
}

// source line 1186
unsafe extern "C" fn __cam_isp_ctx_enqueue_init_request(mut ctx: *mut cam_context, mut req: *mut cam_ctx_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_old: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_pf: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp_old: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_isp_new: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_update_old: *mut cam_isp_prepare_hw_update_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data);
    let mut req_update_new: *mut cam_isp_prepare_hw_update_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data);
    let mut hw_update_data: *mut cam_isp_prepare_hw_update_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data);
    let mut kmd_buff_old: *mut cam_kmd_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_kmd_buf_info);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    '__lbl_end: {
        rc = (0 as i32);
        kmd_buff_old = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_kmd_buf_info);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_enqueue_init_request\0".as_ptr()) as *const u8), (1205 as i32), ((b"INIT packet added req id: %llu, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            break '__lbl_end;
        }
        req_old = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        req_isp_old = (((*(req_old)).req_priv) as *mut cam_isp_ctx_req);
        req_isp_new = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        if ((((*(req_isp_old)).hw_update_data).packet_opcode_type) == ((((1 as i32)) as u32))) {
            if (((((*(req_isp_old)).num_cfg).wrapping_add((*(req_isp_new)).num_cfg))) >= ((*(ctx)).max_hw_update_entries)) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_enqueue_init_request\0".as_ptr()) as *const u8), (1220 as i32), ((b"Can not merge INIT pkt num_cfgs = %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (((*(req_isp_old)).num_cfg).wrapping_add((*(req_isp_new)).num_cfg)), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                rc = ((12 as i32)).wrapping_neg();
            }
            if (((((*(req_isp_old)).num_fence_map_out) != ((0 as u32)))) || ((((*(req_isp_old)).num_fence_map_in) != ((0 as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_enqueue_init_request\0".as_ptr()) as *const u8), (1227 as i32), ((b"Invalid INIT pkt sequence, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            if (!((rc) != 0)) {
                memcpy((((*(req_isp_old)).fence_map_out) as *mut core::ffi::c_void), (((*(req_isp_new)).fence_map_out) as *const core::ffi::c_void), (((48u64)).wrapping_mul((((*(req_isp_new)).num_fence_map_out) as u64))));
                (*(req_isp_old)).num_fence_map_out = (*(req_isp_new)).num_fence_map_out;
                memcpy((((*(req_isp_old)).fence_map_in) as *mut core::ffi::c_void), (((*(req_isp_new)).fence_map_in) as *const core::ffi::c_void), (((48u64)).wrapping_mul((((*(req_isp_new)).num_fence_map_in) as u64))));
                (*(req_isp_old)).num_fence_map_in = (*(req_isp_new)).num_fence_map_in;
                memcpy((((((((*(req_isp_old)).cfg).wrapping_offset(((*(req_isp_old)).num_cfg) as isize))) as *mut cam_hw_update_entry)) as *mut core::ffi::c_void), (((*(req_isp_new)).cfg) as *const core::ffi::c_void), (((32u64)).wrapping_mul((((*(req_isp_new)).num_cfg) as u64))));
                { let __lp = ((&raw mut (*(ctx_isp)).init_pending_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_enqueue_init_request\0".as_ptr()) as *const u8), (1256 as i32), ((b"Enqueue req id: %llu, to old req: %llu,, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req_old)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if !((*(req_old)).packet).is_null() {
                    kmd_buff_old = (((&raw mut ((*(req_isp_old)).hw_update_data).kmd_cmd_buff_info)) as *mut cam_kmd_buf_info);
                    cam_mem_put_kref((*(kmd_buff_old)).handle);
                    cam_common_mem_free((*(req_old)).packet);
                    (*(req_old)).packet = (*(req)).packet;
                    (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                req_pf = ((((*(req_old)).pf_data).req) as *mut cam_ctx_request);
                (*(req_pf)).packet = (*(req_old)).packet;
                if (((*(req_isp_new)).hw_update_data).num_reg_dump_buf) != 0 {
                    req_update_new = (((&raw mut (*(req_isp_new)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data);
                    req_update_old = (((&raw mut (*(req_isp_old)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data);
                    memcpy((((((&raw mut (*(req_update_old)).reg_dump_buf_desc)) as *mut [cam_cmd_buf_desc; 10])) as *mut core::ffi::c_void), (((((&raw mut (*(req_update_new)).reg_dump_buf_desc)) as *mut [cam_cmd_buf_desc; 10])) as *const core::ffi::c_void), (((24u64)).wrapping_mul((((*(req_update_new)).num_reg_dump_buf) as u64))));
                    (*(req_update_old)).num_reg_dump_buf = (*(req_update_new)).num_reg_dump_buf;
                }
                hw_update_data = (((&raw mut (*(req_isp_new)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data);
                ((*(req_isp_old)).hw_update_data).frame_header_res_id = ((*(req_isp_new)).hw_update_data).frame_header_res_id;
                ((*(req_isp_old)).hw_update_data).frame_header_cpu_addr = (*(hw_update_data)).frame_header_cpu_addr;
                if ((*(req_isp_new)).hw_update_data).mup_en {
                    ((*(req_isp_old)).hw_update_data).mup_en = ((*(req_isp_new)).hw_update_data).mup_en;
                    ((*(req_isp_old)).hw_update_data).mup_val = ((*(req_isp_new)).hw_update_data).mup_val;
                    ((*(req_isp_old)).hw_update_data).num_exp = ((*(req_isp_new)).hw_update_data).num_exp;
                }
                __cam_isp_ctx_copy_fcg_params(hw_update_data, req_isp_old, req_isp_new);
                if (((*(req_isp_new)).hw_update_data).bw_clk_config).bw_config_valid {
                    memcpy((((((&raw mut (((*(req_isp_old)).hw_update_data).bw_clk_config).bw_config)) as *mut cam_isp_bw_config_internal)) as *mut core::ffi::c_void), (((((&raw mut (((*(req_isp_new)).hw_update_data).bw_clk_config).bw_config)) as *mut cam_isp_bw_config_internal)) as *const core::ffi::c_void), (152u64));
                    memcpy((((((&raw mut (((*(req_isp_old)).hw_update_data).bw_clk_config).bw_config_v2)) as *mut cam_isp_bw_config_internal_v2)) as *mut core::ffi::c_void), (((((&raw mut (((*(req_isp_new)).hw_update_data).bw_clk_config).bw_config_v2)) as *mut cam_isp_bw_config_internal_v2)) as *const core::ffi::c_void), (1608u64));
                    (((*(req_isp_old)).hw_update_data).bw_clk_config).bw_config_valid = ((1 as i32)) != 0;
                }
                if (((*(req_isp_new)).hw_update_data).bw_clk_config).ife_clock_config_valid {
                    memcpy((((((&raw mut (((*(req_isp_old)).hw_update_data).bw_clk_config).ife_clock_config)) as *mut cam_isp_clock_config_internal)) as *mut core::ffi::c_void), (((((&raw mut (((*(req_isp_new)).hw_update_data).bw_clk_config).ife_clock_config)) as *mut cam_isp_clock_config_internal)) as *const core::ffi::c_void), (64u64));
                    (((*(req_isp_old)).hw_update_data).bw_clk_config).ife_clock_config_valid = ((1 as i32)) != 0;
                }
                if (((*(req_isp_new)).hw_update_data).bw_clk_config).sfe_clock_config_valid {
                    memcpy((((((&raw mut (((*(req_isp_old)).hw_update_data).bw_clk_config).sfe_clock_config)) as *mut cam_isp_clock_config_internal)) as *mut core::ffi::c_void), (((((&raw mut (((*(req_isp_new)).hw_update_data).bw_clk_config).sfe_clock_config)) as *mut cam_isp_clock_config_internal)) as *const core::ffi::c_void), (64u64));
                    (((*(req_isp_old)).hw_update_data).bw_clk_config).sfe_clock_config_valid = ((1 as i32)) != 0;
                }
                memcpy((((((&raw mut ((*(req_isp_old)).hw_update_data).isp_drv_config)) as *mut cam_isp_drv_config)) as *mut core::ffi::c_void), (((((&raw mut ((*(req_isp_new)).hw_update_data).isp_drv_config)) as *mut cam_isp_drv_config)) as *const core::ffi::c_void), (40u64));
                { let __lp = ((&raw mut (*(req_isp_old)).num_cfg)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(req_isp_new)).num_cfg); *__lp = __nv; __nv };
                (*(req_old)).request_id = (*(req)).request_id;
                list_splice_init((((&raw mut (*(req)).buf_tracker)) as *mut list_head), (((&raw mut (*(req_old)).buf_tracker)) as *mut list_head));
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
            }
        } else {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_enqueue_init_request\0".as_ptr()) as *const u8), (1340 as i32), ((b"Received Update pkt before INIT pkt. req_id= %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 1348
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_move_req_to_free_list(mut ctx: *mut cam_context, mut req: *mut cam_ctx_request) {
    let mut req_isp: *mut cam_isp_ctx_req = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    let mut kmd_cmd_buff_info: *mut cam_kmd_buf_info = (((&raw mut ((*(req_isp)).hw_update_data).kmd_cmd_buff_info)) as *mut cam_kmd_buf_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_move_req_to_free_list\0".as_ptr()) as *const u8), (1356 as i32), ((b"Free req id: %lld, packet: 0x%x, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req)).packet, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if !((*(req)).packet).is_null() {
        cam_mem_put_kref((*(kmd_cmd_buff_info)).handle);
        cam_common_mem_free((*(req)).packet);
        (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
}

// source line 1366
unsafe extern "C" fn __cam_isp_ife_sfe_resource_handle_id_to_type(mut resource_handle: u32) -> *mut u8 {
    match ((resource_handle) as i128) {
        12288 => '__kf_sw_1: {
            return ((b"IFE_FULL\0".as_ptr()) as *mut u8);
        },
        12289 => '__kf_sw_1: {
            return ((b"IFE_DS4\0".as_ptr()) as *mut u8);
        },
        12290 => '__kf_sw_1: {
            return ((b"IFE_DS16\0".as_ptr()) as *mut u8);
        },
        12291 => '__kf_sw_1: {
            return ((b"IFE_RAW_DUMP\0".as_ptr()) as *mut u8);
        },
        12292 => '__kf_sw_1: {
            return ((b"IFE_FD\0".as_ptr()) as *mut u8);
        },
        12293 => '__kf_sw_1: {
            return ((b"IFE_PDAF\0".as_ptr()) as *mut u8);
        },
        12294 => '__kf_sw_1: {
            return ((b"IFE_RDI_0\0".as_ptr()) as *mut u8);
        },
        12295 => '__kf_sw_1: {
            return ((b"IFE_RDI_1\0".as_ptr()) as *mut u8);
        },
        12296 => '__kf_sw_1: {
            return ((b"IFE_RDI_2\0".as_ptr()) as *mut u8);
        },
        12297 => '__kf_sw_1: {
            return ((b"IFE_RDI_3\0".as_ptr()) as *mut u8);
        },
        12298 => '__kf_sw_1: {
            return ((b"IFE_STATS_HDR_BE\0".as_ptr()) as *mut u8);
        },
        12299 => '__kf_sw_1: {
            return ((b"IFE_STATS_HDR_BHIST\0".as_ptr()) as *mut u8);
        },
        12300 => '__kf_sw_1: {
            return ((b"IFE_STATS_TL_BG\0".as_ptr()) as *mut u8);
        },
        12301 => '__kf_sw_1: {
            return ((b"IFE_STATS_BF\0".as_ptr()) as *mut u8);
        },
        12302 => '__kf_sw_1: {
            return ((b"IFE_STATS_AWB_BG\0".as_ptr()) as *mut u8);
        },
        12303 => '__kf_sw_1: {
            return ((b"IFE_STATS_BHIST\0".as_ptr()) as *mut u8);
        },
        12304 => '__kf_sw_1: {
            return ((b"IFE_STATS_RS\0".as_ptr()) as *mut u8);
        },
        12305 => '__kf_sw_1: {
            return ((b"IFE_STATS_CS\0".as_ptr()) as *mut u8);
        },
        12306 => '__kf_sw_1: {
            return ((b"IFE_STATS_IHIST\0".as_ptr()) as *mut u8);
        },
        12307 => '__kf_sw_1: {
            return ((b"IFE_FULL_DISP\0".as_ptr()) as *mut u8);
        },
        12308 => '__kf_sw_1: {
            return ((b"IFE_DS4_DISP\0".as_ptr()) as *mut u8);
        },
        12309 => '__kf_sw_1: {
            return ((b"IFE_DS16_DISP\0".as_ptr()) as *mut u8);
        },
        12310 => '__kf_sw_1: {
            return ((b"IFE_2PD\0".as_ptr()) as *mut u8);
        },
        12312 => '__kf_sw_1: {
            return ((b"IFE_LCR\0".as_ptr()) as *mut u8);
        },
        12315 => '__kf_sw_1: {
            return ((b"IFE_AWB_BFW\0".as_ptr()) as *mut u8);
        },
        12314 => '__kf_sw_1: {
            return ((b"IFE_PREPROCESS_2PD\0".as_ptr()) as *mut u8);
        },
        12316 => '__kf_sw_1: {
            return ((b"IFE_STATS_AEC_BE\0".as_ptr()) as *mut u8);
        },
        12317 => '__kf_sw_1: {
            return ((b"IFE_LTM_STATS\0".as_ptr()) as *mut u8);
        },
        12318 => '__kf_sw_1: {
            return ((b"IFE_STATS_GTM_BHIST\0".as_ptr()) as *mut u8);
        },
        12319 => '__kf_sw_1: {
            return ((b"IFE_STATS_BG\0".as_ptr()) as *mut u8);
        },
        12320 => '__kf_sw_1: {
            return ((b"IFE_PREPROCESS_RAW\0".as_ptr()) as *mut u8);
        },
        12313 => '__kf_sw_1: {
            return ((b"IFE_SPARSE_PD\0".as_ptr()) as *mut u8);
        },
        12321 => '__kf_sw_1: {
            return ((b"IFE_STATS_CAF\0".as_ptr()) as *mut u8);
        },
        12322 => '__kf_sw_1: {
            return ((b"IFE_STATS_BAYER_RS\0".as_ptr()) as *mut u8);
        },
        12323 => '__kf_sw_1: {
            return ((b"IFE_PDAF_PARSED_DATA\0".as_ptr()) as *mut u8);
        },
        12324 => '__kf_sw_1: {
            return ((b"IFE_STATS_ALSC\0".as_ptr()) as *mut u8);
        },
        12325 => '__kf_sw_1: {
            return ((b"IFE_DS2\0".as_ptr()) as *mut u8);
        },
        12326 => '__kf_sw_1: {
            return ((b"IFE_IR\0".as_ptr()) as *mut u8);
        },
        12327 => '__kf_sw_1: {
            return ((b"IFE_RDI_4\0".as_ptr()) as *mut u8);
        },
        12328 => '__kf_sw_1: {
            return ((b"IFE_STATS_TMC_BHIST\0".as_ptr()) as *mut u8);
        },
        12329 => '__kf_sw_1: {
            return ((b"IFE_STATS_AF_BHIST\0".as_ptr()) as *mut u8);
        },
        12330 => '__kf_sw_1: {
            return ((b"IFE_STATS_AEC_BHIST\0".as_ptr()) as *mut u8);
        },
        24576 => '__kf_sw_1: {
            return ((b"SFE_RDI_0\0".as_ptr()) as *mut u8);
        },
        24577 => '__kf_sw_1: {
            return ((b"SFE_RDI_1\0".as_ptr()) as *mut u8);
        },
        24578 => '__kf_sw_1: {
            return ((b"SFE_RDI_2\0".as_ptr()) as *mut u8);
        },
        24579 => '__kf_sw_1: {
            return ((b"SFE_RDI_3\0".as_ptr()) as *mut u8);
        },
        24580 => '__kf_sw_1: {
            return ((b"SFE_RDI_4\0".as_ptr()) as *mut u8);
        },
        24581 => '__kf_sw_1: {
            return ((b"SFE_BE_STATS_0\0".as_ptr()) as *mut u8);
        },
        24583 => '__kf_sw_1: {
            return ((b"SFE_BE_STATS_1\0".as_ptr()) as *mut u8);
        },
        24585 => '__kf_sw_1: {
            return ((b"SFE_BE_STATS_2\0".as_ptr()) as *mut u8);
        },
        24582 => '__kf_sw_1: {
            return ((b"SFE_BHIST_STATS_0\0".as_ptr()) as *mut u8);
        },
        24584 => '__kf_sw_1: {
            return ((b"SFE_BHIST_STATS_1\0".as_ptr()) as *mut u8);
        },
        24586 => '__kf_sw_1: {
            return ((b"SFE_BHIST_STATS_2\0".as_ptr()) as *mut u8);
        },
        24587 => '__kf_sw_1: {
            return ((b"SFE_LCR\0".as_ptr()) as *mut u8);
        },
        24588 => '__kf_sw_1: {
            return ((b"SFE_PROCESSED_RAW\0".as_ptr()) as *mut u8);
        },
        24589 => '__kf_sw_1: {
            return ((b"SFE_IR\0".as_ptr()) as *mut u8);
        },
        24590 => '__kf_sw_1: {
            return ((b"SFE_RS_STATS_0\0".as_ptr()) as *mut u8);
        },
        24591 => '__kf_sw_1: {
            return ((b"SFE_RS_STATS_1\0".as_ptr()) as *mut u8);
        },
        24592 => '__kf_sw_1: {
            return ((b"SFE_RS_STATS_2\0".as_ptr()) as *mut u8);
        },
        24593 => '__kf_sw_1: {
            return ((b"HDR_STATS\0".as_ptr()) as *mut u8);
        },
        20481 => '__kf_sw_1: {
            return ((b"SFE_RD_0\0".as_ptr()) as *mut u8);
        },
        20482 => '__kf_sw_1: {
            return ((b"SFE_RD_1\0".as_ptr()) as *mut u8);
        },
        20483 => '__kf_sw_1: {
            return ((b"SFE_RD_2\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid_Resource_Type\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 1441
unsafe extern "C" fn __cam_isp_tfe_resource_handle_id_to_type(mut resource_handle: u32) -> *const u8 {
    match ((resource_handle) as i128) {
        1 => '__kf_sw_1: {
            return ((b"TFE_FULL\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TFE_RAW_DUMP\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TFE_PDAF\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TFE_RDI_0\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"TFE_RDI_1\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"TFE_RDI_2\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"TFE_STATS_HDR_BE\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"TFE_STATS_HDR_BHIST\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"TFE_STATS_TL_BG\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"TFE_STATS_BF\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"TFE_STATS_AWB_BG\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"TFE_STATS_RS\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"TFE_DS_4\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"TFE_DS_16\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"TFE_AI\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid_Resource_Type\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1466
unsafe extern "C" fn __cam_isp_resource_handle_id_to_type(mut device_type: u32, mut resource_handle: u32) -> *const u8 {
    match ((device_type) as i128) {
        65538 | 65555 => '__kf_sw_1: {
            return ((__cam_isp_ife_sfe_resource_handle_id_to_type(resource_handle)) as *const u8);
        },
        65552 => '__kf_sw_1: {
            return __cam_isp_tfe_resource_handle_id_to_type(resource_handle);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID_DEV_TYPE\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1480
unsafe extern "C" fn __cam_isp_ctx_get_event_ts(mut evt_id: u32, mut evt_data: *mut core::ffi::c_void) -> u64 {
    let mut ts: u64 = (0 as u64);
    if (!(!(evt_data).is_null())) {
        return (0 as u64);
    }
    match ((evt_id) as i128) {
        0 => '__kf_sw_1: {
            ts = (*(((evt_data) as *mut cam_isp_hw_error_event_data))).timestamp;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ts = (*(((evt_data) as *mut cam_isp_hw_sof_event_data))).timestamp;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ts = (*(((evt_data) as *mut cam_isp_hw_reg_update_event_data))).timestamp;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ts = (*(((evt_data) as *mut cam_isp_hw_epoch_event_data))).timestamp;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ts = (*(((evt_data) as *mut cam_isp_hw_eof_event_data))).timestamp;
            break '__kf_sw_1;
        },
        5 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_get_event_ts\0".as_ptr()) as *const u8), (1512 as i32), ((b"Invalid Event Type %d\0".as_ptr()) as *const u8), evt_id);
 };
}
 };
        },
    }
    return ts;
}

// source line 1518
unsafe extern "C" fn __cam_isp_ctx_get_hw_timestamp(mut ctx: *mut cam_context, mut prev_ts: *mut u64, mut curr_ts: *mut u64, mut boot_ts: *mut u64) -> i32 {
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut rc: i32 = 0 as i32;
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (hw_cmd_args).cmd_type = (0 as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    (isp_hw_cmd_args).cmd_type = (((8 as i32)) as u32);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*(ctx)).ctxt_to_hw_map, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    if (((((isp_hw_cmd_args).u).sof_ts).prev) >= ((((isp_hw_cmd_args).u).sof_ts).curr)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_get_hw_timestamp\0".as_ptr()) as *const u8), (1536 as i32), ((b"ctx:%u link:0x%x prev timestamp greater than curr timestamp\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(prev_ts)) = (((isp_hw_cmd_args).u).sof_ts).prev;
    (*(curr_ts)) = (((isp_hw_cmd_args).u).sof_ts).curr;
    (*(boot_ts)) = (((isp_hw_cmd_args).u).sof_ts).boot;
    return (0 as i32);
}

// source line 1547
unsafe extern "C" fn __cam_isp_ctx_get_cdm_done_timestamp(mut ctx: *mut cam_context, mut last_cdm_done_req: *mut u64) -> i32 {
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut ts: tm = core::mem::zeroed::<tm>();
    let mut rc: i32 = 0 as i32;
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (hw_cmd_args).cmd_type = (0 as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    (isp_hw_cmd_args).cmd_type = (((6 as i32)) as u32);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*(ctx)).ctxt_to_hw_map, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        return rc;
    }
    (*(last_cdm_done_req)) = ((isp_hw_cmd_args).u).last_cdm_done;
    (*(ctx)).cdm_done_ts = (isp_hw_cmd_args).cdm_done_ts;
    time64_to_tm(((isp_hw_cmd_args).cdm_done_ts).tv_sec, (0 as i32), (((&raw mut (ts))) as *mut tm));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_get_cdm_done_timestamp\0".as_ptr()) as *const u8), (1571 as i32), ((b"last_cdm_done req: %llu ctx: %u link: 0x%x time[%d-%d %d:%d:%d.%lld]\0".as_ptr()) as *const u8), last_cdm_done_req, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (((ts).tm_mon).wrapping_add((1 as i32))), (ts).tm_mday, (ts).tm_hour, (ts).tm_min, (ts).tm_sec, { let __a: i64 = ((isp_hw_cmd_args).cdm_done_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return (0 as i32);
}

// source line 1576
unsafe extern "C" fn __cam_isp_ctx_recover_sof_timestamp(mut ctx: *mut cam_context, mut request_id: u64) -> i32 {
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut prev_ts: u64 = 0 as u64;
    let mut curr_ts: u64 = 0 as u64;
    let mut boot_ts: u64 = 0 as u64;
    let mut a: u64 = 0 as u64;
    let mut b: u64 = 0 as u64;
    let mut c: u64 = 0 as u64;
    let mut rc: i32 = __cam_isp_ctx_get_hw_timestamp(ctx, (((&raw mut (prev_ts))) as *mut u64), (((&raw mut (curr_ts))) as *mut u64), (((&raw mut (boot_ts))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_recover_sof_timestamp\0".as_ptr()) as *const u8), (1586 as i32), ((b"ctx:%u link: 0x%x Failed to get timestamp from HW\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return rc;
    }
    a = (*(ctx_isp)).sof_timestamp_val;
    if ((a) == (prev_ts)) {
        b = curr_ts;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_recover_sof_timestamp\0".as_ptr()) as *const u8), (1602 as i32), ((b"ctx:%u link:0x%x recover time(last:0x%llx,curr:0x%llx)req:%llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, a, b, request_id);
 };
}
 };
    } else {
        if ((a) < (prev_ts)) {
            b = prev_ts;
            c = curr_ts;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_recover_sof_timestamp\0".as_ptr()) as *const u8), (1610 as i32), ((b"ctx:%u link:0x%x recover time(last:0x%llx,prev:0x%llx,curr:0x%llx)req:%llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, a, b, c, request_id);
 };
}
 };
        } else {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_recover_sof_timestamp\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_recover_sof_timestamp\0".as_ptr()) as *const u8), (1615 as i32), ((b"ctx:%u link: 0x%x erroneous call to SOF recovery(last:0x%llx, prev:0x%llx, curr:0x%llx) req: %llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, a, prev_ts, curr_ts, request_id);
 };
 };
            return (0 as i32);
        }
    }
    (*(ctx_isp)).boot_timestamp = ((boot_ts).wrapping_add(((b).wrapping_sub(curr_ts))));
    (*(ctx_isp)).sof_timestamp_val = b;
    { let __lp = ((&raw mut (*(ctx_isp)).frame_id)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 1625
unsafe extern "C" fn __cam_isp_ctx_send_sof_boot_timestamp(mut ctx_isp: *mut cam_isp_context, mut request_id: u64, mut sof_event_status: u32, mut shutter_event: *mut shutter_event) {
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    (req_msg).session_hdl = (*((*(ctx_isp)).base)).session_hdl;
    (((req_msg).u).frame_msg).frame_id = (*(ctx_isp)).frame_id;
    (((req_msg).u).frame_msg).request_id = request_id;
    (((req_msg).u).frame_msg).timestamp = (*(ctx_isp)).boot_timestamp;
    (((req_msg).u).frame_msg).link_hdl = (*((*(ctx_isp)).base)).link_hdl;
    (((req_msg).u).frame_msg).sof_status = sof_event_status;
    (((req_msg).u).frame_msg).frame_id_meta = (*(ctx_isp)).frame_id_meta;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_send_sof_boot_timestamp\0".as_ptr()) as *const u8), (1642 as i32), ((b"request id:%lld frame number:%lld boot time stamp:0x%llx status:%u\0".as_ptr()) as *const u8), request_id, (*(ctx_isp)).frame_id, (*(ctx_isp)).boot_timestamp, sof_event_status);
 };
}
 };
    (*(shutter_event)).frame_id = (*(ctx_isp)).frame_id;
    (*(shutter_event)).req_id = request_id;
    (*(shutter_event)).boot_ts = (((*(ctx_isp)).boot_timestamp) as i64);
    (*(shutter_event)).sof_ts = (((*(ctx_isp)).sof_timestamp_val) as i64);
    if (cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((2 as i32)) as u32), (((134217728 as i32)) as u32))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_send_sof_boot_timestamp\0".as_ptr()) as *const u8), (1653 as i32), ((b"Error in notifying the boot time for req id:%lld\0".as_ptr()) as *const u8), request_id);
 };
    }
    __cam_isp_ctx_update_event_record(ctx_isp, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), ((shutter_event) as *mut core::ffi::c_void));
}

// source line 1659
unsafe extern "C" fn __cam_isp_ctx_send_unified_timestamp(mut ctx_isp: *mut cam_isp_context, mut request_id: u64, mut shutter_event: *mut shutter_event) {
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    (req_msg).session_hdl = (*((*(ctx_isp)).base)).session_hdl;
    (((req_msg).u).frame_msg_v2).frame_id = (*(ctx_isp)).frame_id;
    (((req_msg).u).frame_msg_v2).request_id = request_id;
    (*((((&raw mut (((req_msg).u).frame_msg_v2).timestamps)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (if ((request_id) == ((0 as u64))) { (0 as u64) } else { (*(ctx_isp)).sof_timestamp_val });
    (*((((&raw mut (((req_msg).u).frame_msg_v2).timestamps)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (*(ctx_isp)).boot_timestamp;
    (((req_msg).u).frame_msg_v2).link_hdl = (*((*(ctx_isp)).base)).link_hdl;
    (((req_msg).u).frame_msg_v2).frame_id_meta = (*(ctx_isp)).frame_id_meta;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_send_unified_timestamp\0".as_ptr()) as *const u8), (1678 as i32), ((b"link hdl 0x%x request id:%lld frame number:%lld SOF time stamp:0x%llx ctx %d\t\tboot time stamp:0x%llx\0".as_ptr()) as *const u8), (*((*(ctx_isp)).base)).link_hdl, request_id, (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*((*(ctx_isp)).base)).ctx_id, (*(ctx_isp)).boot_timestamp);
 };
}
 };
    (*(shutter_event)).frame_id = (*(ctx_isp)).frame_id;
    (*(shutter_event)).req_id = request_id;
    (*(shutter_event)).boot_ts = (((*(ctx_isp)).boot_timestamp) as i64);
    (*(shutter_event)).sof_ts = (((*(ctx_isp)).sof_timestamp_val) as i64);
    if (cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((5 as i32)) as u32), (((134217728 as i32)) as u32))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_send_unified_timestamp\0".as_ptr()) as *const u8), (1688 as i32), ((b"Error in notifying the sof and boot time for req id:%lld\0".as_ptr()) as *const u8), request_id);
 };
    }
    __cam_isp_ctx_update_event_record(ctx_isp, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), ((shutter_event) as *mut core::ffi::c_void));
}

// source line 1693
unsafe extern "C" fn __cam_isp_ctx_send_sof_timestamp_frame_header(mut ctx_isp: *mut cam_isp_context, mut frame_header_cpu_addr: *mut u32, mut request_id: u64, mut sof_event_status: u32) {
    let mut time32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut timestamp: u64 = (0 as u64);
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    time32 = frame_header_cpu_addr;
    timestamp = (((*(time32).wrapping_offset(((1 as i32)) as isize))) as u64);
    timestamp = ((timestamp) << (((24 as i32)) as u32));
    { let __old = timestamp; let __nv = (__old | ((((((*(time32).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) as u64))); timestamp = __nv; __nv };
    timestamp = mul_u64_u32_div(timestamp, (((10000 as i32)) as u32), (((192 as i32)) as u32));
    (*(ctx_isp)).sof_timestamp_val = timestamp;
    (req_msg).session_hdl = (*((*(ctx_isp)).base)).session_hdl;
    (((req_msg).u).frame_msg).frame_id = (*(ctx_isp)).frame_id;
    (((req_msg).u).frame_msg).request_id = request_id;
    (((req_msg).u).frame_msg).timestamp = (*(ctx_isp)).sof_timestamp_val;
    (((req_msg).u).frame_msg).link_hdl = (*((*(ctx_isp)).base)).link_hdl;
    (((req_msg).u).frame_msg).sof_status = sof_event_status;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_send_sof_timestamp_frame_header\0".as_ptr()) as *const u8), (1720 as i32), ((b"request id:%lld frame number:%lld SOF time stamp:0x%llx status:%u\0".as_ptr()) as *const u8), request_id, (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, sof_event_status);
 };
}
 };
    if (cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (0 as u32), (((134217728 as i32)) as u32))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_send_sof_timestamp_frame_header\0".as_ptr()) as *const u8), (1726 as i32), ((b"Error in notifying the sof time for req id:%lld\0".as_ptr()) as *const u8), request_id);
 };
    }
}

// source line 1729
unsafe extern "C" fn __cam_isp_ctx_send_sof_timestamp(mut ctx_isp: *mut cam_isp_context, mut request_id: u64, mut sof_event_status: u32) {
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut shutter_event: shutter_event = core::mem::zeroed::<shutter_event>();
    '__lbl_end: {
        ctx = (*(ctx_isp)).base;
        shutter_event = { let mut __init: shutter_event = core::mem::zeroed();
__init.frame_id = (0 as u64);
__init };
        if (((((*(ctx_isp)).reported_frame_id) == ((*(ctx_isp)).frame_id))) || ((((*(ctx_isp)).last_sof_timestamp) >= ((*(ctx_isp)).sof_timestamp_val)))) {
            if (__cam_isp_ctx_recover_sof_timestamp((*(ctx_isp)).base, request_id)) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1741 as i32), ((b"Missed SOF.No SOF timestamp recovery,ctx:%u,link:0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
        }
        if ((((request_id) == ((0 as u64)))) && ((((*(ctx_isp)).reported_frame_id) == ((*(ctx_isp)).frame_id)))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1747 as i32), ((b"Missed SOF Recovery for invalid req, Skip notificaiton to userspace Ctx: %u link: 0x%x frame_id %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).frame_id);
 };
 };
            return;
        }
        (*(ctx_isp)).reported_frame_id = (*(ctx_isp)).frame_id;
        (shutter_event).status = sof_event_status;
        if (((*(ctx_isp)).last_sof_timestamp) >= ((*(ctx_isp)).sof_timestamp_val)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1758 as i32), ((b"SOF timestamp recovery fail, current timestamp:0x%llx, last timestamp:0x%llx, ctx:%u, link:0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).sof_timestamp_val, (*(ctx_isp)).last_sof_timestamp, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return;
        }
        if ((frame_interval_para) > ((((1 as i32)) as u32))) {
            cam_isp_detect_framerate(ctx_isp, frame_interval_para);
        } else {
            if ((frame_interval_para) == ((((1 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1766 as i32), ((b"ERROR, the frame interval num must greater than 1\0".as_ptr()) as *const u8));
 };
}
 };
            }
        }
        if ((((((*(ctx_isp)).v4l2_event_sub_ids) & ((((32 as i32)) as u32)))) != 0) && ((!((*(ctx_isp)).use_frame_header_ts)))) {
            __cam_isp_ctx_send_unified_timestamp(ctx_isp, request_id, (((&raw mut (shutter_event))) as *mut shutter_event));
            return;
        }
        if ((((((*(ctx_isp)).use_frame_header_ts) as i32)) != 0) || (((request_id) == ((0 as u64))))) {
            break '__lbl_end;
        }
        (req_msg).session_hdl = (*((*(ctx_isp)).base)).session_hdl;
        (((req_msg).u).frame_msg).frame_id = (*(ctx_isp)).frame_id;
        (((req_msg).u).frame_msg).request_id = request_id;
        (((req_msg).u).frame_msg).timestamp = (*(ctx_isp)).sof_timestamp_val;
        (((req_msg).u).frame_msg).link_hdl = (*((*(ctx_isp)).base)).link_hdl;
        (((req_msg).u).frame_msg).sof_status = sof_event_status;
        (((req_msg).u).frame_msg).frame_id_meta = (*(ctx_isp)).frame_id_meta;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1790 as i32), ((b"request id:%lld frame number:%lld SOF time stamp:0x%llx status:%u ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), request_id, (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, sof_event_status, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (0 as u32), (((134217728 as i32)) as u32))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_send_sof_timestamp\0".as_ptr()) as *const u8), (1796 as i32), ((b"Error in notifying the sof time for req id:%lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    } // label: end
    __cam_isp_ctx_send_sof_boot_timestamp(ctx_isp, request_id, sof_event_status, (((&raw mut (shutter_event))) as *mut shutter_event));
}

// source line 1803
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_fail_log(mut ctx_isp: *mut cam_isp_context, mut request_id: u64, mut req_isp: *mut cam_isp_ctx_req) {
    let mut i: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut handle_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if (((*(req_isp)).num_fence_map_out) >= ((*((*(ctx_isp)).base)).max_out_map_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8), (1813 as i32), ((b"Num Resources exceed mMAX %d >= %d\0".as_ptr()) as *const u8), (*(req_isp)).num_fence_map_out, (*((*(ctx_isp)).base)).max_out_map_entries);
 };
        return;
    }
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8), (1820 as i32), ((b"Prev Req[%lld] : num_out=%d, num_acked=%d, bubble : report=%d, detected=%d\0".as_ptr()) as *const u8), request_id, (*(req_isp)).num_fence_map_out, (*(req_isp)).num_acked, (*(req_isp)).bubble_report, (((*(req_isp)).bubble_detected) as i32));
 };
 };
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8), (1822 as i32), ((b"Resource Handles that fail to generate buf_done in prev frame\0".as_ptr()) as *const u8));
 };
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
            if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                handle_type = __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle);
                trace_cam_log_event(((b"Buf_done Congestion\0".as_ptr()) as *const u8), handle_type, request_id, ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) as u64));
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_fail_log\0".as_ptr()) as *const u8), (1836 as i32), ((b"Resource_Handle: [%s][0x%x] Sync_ID: [0x%x]\0".as_ptr()) as *const u8), handle_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id);
 };
 };
            }
        }
    }
    { let __lp = ((&raw mut (*(ctx_isp)).congestion_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(ctx_isp)).congestion_cnt) >= ((((3 as i32)) as u32)))) && ((!((*(ctx_isp)).sof_dbg_irq_en)))) {
        __cam_isp_ctx_handle_sof_freeze_evt(ctx);
    }
}

// source line 1848
unsafe extern "C" fn __cam_isp_context_reset_internal_recovery_params(mut ctx_isp: *mut cam_isp_context) {
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
    (*(ctx_isp)).aeb_error_cnt = (0 as u32);
    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
    (*(ctx_isp)).congestion_cnt = (0 as u32);
    (*(ctx_isp)).sof_dbg_irq_en = ((0 as i32)) != 0;
}

// source line 1859
unsafe extern "C" fn __cam_isp_context_try_internal_recovery(mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    '__lbl_end: {
        rc = (0 as i32);
        ctx = (*(ctx_isp)).base;
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (((*(req)).request_id) == ((*(ctx_isp)).recovery_req_id)) {
                rc = __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((7 as i32)) as u32), (*(ctx_isp)).recovery_req_id, ctx_isp);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_context_try_internal_recovery\0".as_ptr()) as *const u8), (1884 as i32), ((b"Unable to perform internal recovery [bubble reporting failed] for req: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    __cam_isp_context_reset_internal_recovery_params(ctx_isp);
                    (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
                    break '__lbl_end;
                }
                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_context_try_internal_recovery\0".as_ptr()) as *const u8), (1895 as i32), ((b"Internal recovery for req: %llu in ctx: %u on link: 0x%x triggered\0".as_ptr()) as *const u8), (*(ctx_isp)).recovery_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                break '__lbl_end;
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (((*(req)).request_id) == ((*(ctx_isp)).recovery_req_id)) {
                rc = __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((7 as i32)) as u32), (*(ctx_isp)).recovery_req_id, ctx_isp);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_context_try_internal_recovery\0".as_ptr()) as *const u8), (1917 as i32), ((b"Unable to perform internal recovery [bubble reporting failed] for req: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    __cam_isp_context_reset_internal_recovery_params(ctx_isp);
                    (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
                    break '__lbl_end;
                }
                (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_context_try_internal_recovery\0".as_ptr()) as *const u8), (1925 as i32), ((b"Internal recovery for req: %llu in ctx: %u on link: 0x%x triggered\0".as_ptr()) as *const u8), (*(ctx_isp)).recovery_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                break '__lbl_end;
            }
        }
        __cam_isp_context_reset_internal_recovery_params(ctx_isp);
    } // label: end
    return rc;
    0 as i32
}

// source line 1937
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_for_req_list(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut buf_done_req_id: u64 = 0 as u64;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    buf_done_req_id = (*(req)).request_id;
    if ((((((*(req_isp)).bubble_detected) as i32)) != 0) && (((*(req_isp)).bubble_report) != 0)) {
        (*(req_isp)).num_acked = (0 as u32);
        (*(req_isp)).num_deferred_acks = (0 as u32);
        (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
        if ((buf_done_req_id) <= ((((*(ctx)).last_flush_req) as u64))) {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
                    rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_req_list\0".as_ptr()) as *const u8), (1977 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                    }
                }
            }
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_req_list\0".as_ptr()) as *const u8), (1989 as i32), ((b"Move active request %lld to free list(cnt = %d) [flushed], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), buf_done_req_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            (*(ctx_isp)).last_bufdone_err_apply_req_id = (0 as i64);
        } else {
            list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_req_list\0".as_ptr()) as *const u8), (1996 as i32), ((b"Move active request %lld to pending list(cnt = %d) [bubble recovery], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        }
    } else {
        if (!((*(ctx_isp)).use_frame_header_ts)) {
            if (((((*(ctx_isp)).reported_req_id) as u64)) < (buf_done_req_id)) {
                (*(ctx_isp)).reported_req_id = ((buf_done_req_id) as i64);
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, buf_done_req_id, (0 as u32));
                (*(ctx_isp)).last_sof_timestamp = (*(ctx_isp)).sof_timestamp_val;
            }
        }
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
        __cam_isp_ctx_move_req_to_free_list(ctx, req);
        (*(req_isp)).reapply_type = (0 as u32);
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        (*(req_isp)).num_acked = (0 as u32);
        (*(req_isp)).num_deferred_acks = (0 as u32);
        if (*(req_isp)).bubble_detected {
            atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
            (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
            (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_req_list\0".as_ptr()) as *const u8), (2030 as i32), ((b"Move active request %lld to free list(cnt = %d) [all fences done], ctx %u link: 0x%x\0".as_ptr()) as *const u8), buf_done_req_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        ((*(ctx_isp)).req_info).last_bufdone_req_id = (((*(req)).request_id) as i64);
        (*(ctx_isp)).last_bufdone_err_apply_req_id = (0 as i64);
    }
    atomic_set((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t), (0 as i32));
    if (((atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0) && ((!(((*(ctx_isp)).active_req_cnt) != 0)))) {
        __cam_isp_context_try_internal_recovery(ctx_isp);
    }
    cam_cpas_notify_event(((b"IFE BufDone\0".as_ptr()) as *const u8), ((buf_done_req_id) as i32));
    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((5 as i32)) as u32), buf_done_req_id);
    __cam_isp_ctx_update_event_record(ctx_isp, (((4 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return rc;
}

// source line 2051
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_for_request(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32, mut done_next_req: *mut cam_isp_hw_done_event_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut not_found: bool = false;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut handle_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut comp_grp: *mut cam_isp_context_comp_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_check_deferred: {
        rc = (0 as i32);
        not_found = ((0 as i32)) != 0;
        ctx = (*(ctx_isp)).base;
        comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
        trace_cam_buf_done(((b"ISP\0".as_ptr()) as *const u8), ctx, req);
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2071 as i32), ((b"Enter with bubble_state %d, req_bubble_detected %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), bubble_state, (((*(req_isp)).bubble_detected) as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        (*(done_next_req)).resource_handle = (0 as u32);
        (*(done_next_req)).timestamp = (*(done)).timestamp;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
                if (((*(done)).resource_handle) == (((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle)) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((((((((*(done)).is_early_done) as i32)) != 0) && (((((i) as u32)) != ((*(req_isp)).num_fence_map_out))))) && (((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2087 as i32), ((b"Early done already handled for res:%s Req %lld, ignoring\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), (*(req)).request_id);
 };
            return (0 as i32);
        }
        if (((*(done)).hw_type) == ((((7 as i32)) as u32))) {
            comp_grp = (((((*(ctx_isp)).sfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
        } else {
            comp_grp = (((((*(ctx_isp)).vfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
        }
        if (!(!(comp_grp).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2097 as i32), ((b"comp_grp is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        if ((((i) as u32)) == ((*(req_isp)).num_fence_map_out)) {
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(comp_grp)).num_res))) { break '__kf_loop_2; }
                    not_found = ((0 as i32)) != 0;
                    if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(done)).resource_handle)) {
                        continue '__kf_loop_2;
                    }
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((((k) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_3; }
                            if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).resource_handle)) {
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if ((((((k) as u32)) == ((*(req_isp)).num_fence_map_out))) && (((((j) as u32)) != ((((*(comp_grp)).num_res).wrapping_sub((((1 as i32)) as u32))))))) {
                        continue '__kf_loop_2;
                    } else {
                        if ((((k) as u32)) != ((*(req_isp)).num_fence_map_out)) {
                            break '__kf_loop_2;
                        } else {
                            not_found = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
        if not_found {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2140 as i32), ((b"BUF_DONE for res %s not found in Req %lld \0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), (*(req)).request_id);
 };
            (*(done_next_req)).hw_type = (*(done)).hw_type;
            (*(done_next_req)).resource_handle = (*(done)).resource_handle;
            (*(done_next_req)).comp_group_id = (*(done)).comp_group_id;
            (*(done_next_req)).is_early_done = (*(done)).is_early_done;
            break '__lbl_check_deferred;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(comp_grp)).num_res))) { break '__kf_loop_4; }
                if ((((((*(done)).is_early_done) as i32)) != 0) && ((((*(done)).resource_handle) != ((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize)))))) {
                    continue '__kf_loop_4;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_5; }
                        if (((((!(((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) && ((((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle))))) || (((((((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) != 0) && ((((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle))))) && ((((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).hw_ctxt_id)))))) {
                            break '__kf_loop_5;
                        }
                    }
                }
                if ((((j) as u32)) == ((*(req_isp)).num_fence_map_out)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2182 as i32), ((b"BUF_DONE for res %s not active in Req %lld ctx %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    continue '__kf_loop_4;
                }
                if (((!((*(done)).is_early_done))) && (((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id) == (((1 as i32)).wrapping_neg())))) {
                    handle_type = __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle);
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2194 as i32), ((b"Duplicate BUF_DONE for req %lld : i=%d, j=%d, res=%s, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, i, j, handle_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    trace_cam_log_event(((b"Duplicate BufDone\0".as_ptr()) as *const u8), handle_type, (*(req)).request_id, (((*(ctx)).ctx_id) as u64));
                    continue '__kf_loop_4;
                }
                if cam_presil_mode_enabled() {
                    rc = cam_presil_retrieve_buffers_from_packet(((*(req_isp)).hw_update_data).packet, (*(ctx)).img_iommu_hdl, ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle) as i32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2209 as i32), ((b"Failed to retrieve image buffers req_id:%d ctx_id:%u link: 0x%x bubble detected:%d rc:%d\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (((*(req_isp)).bubble_detected) as i32), rc);
 };
                        return rc;
                    }
                }
                if (!((*(req_isp)).bubble_detected)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2224 as i32), ((b"Sync with success: req %lld res 0x%x %s is_early:%s fd 0x%x early_fd %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), (if ((((*(done)).is_early_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    if (*(done)).is_early_done {
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                        if (rc) != 0 {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2233 as i32), ((b"Early Sync failed with rc = %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        }
                    } else {
                        cam_smmu_buffer_tracker_buffer_putref(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).buffer_tracker);
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                        if (rc) != 0 {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2244 as i32), ((b"Sync failed with rc = %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        }
                    }
                } else {
                    if (!(((*(req_isp)).bubble_report) != 0)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2256 as i32), ((b"Sync with failure: req %lld res 0x%x %s is_early:%s fd 0x%x early_fd %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), (if ((((*(done)).is_early_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        if (*(done)).is_early_done {
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                            if (rc) != 0 {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2265 as i32), ((b"Early Sync failed with rc = %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            }
                        } else {
                            cam_smmu_buffer_tracker_buffer_putref(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).buffer_tracker);
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                            if (rc) != 0 {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2275 as i32), ((b"Sync failed with rc = %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            }
                        }
                    } else {
                        if (!((*(done)).is_early_done)) {
                            { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2293 as i32), ((b"buf done with bubble state %d recovery %d for req %lld is_early:%s, ctx %u link: 0x%x\0".as_ptr()) as *const u8), bubble_state, (*(req_isp)).bubble_report, (*(req)).request_id, (if ((((*(done)).is_early_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        continue '__kf_loop_4;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2301 as i32), ((b"req %lld, is_early:%s reset sync id 0x%x early_fd %d ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (if ((((*(done)).is_early_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (!((rc) != 0)) {
                    if (*(done)).is_early_done {
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                    } else {
                        { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                    }
                }
                if ((((((*(ctx_isp)).use_frame_header_ts) as i32)) != 0) && (((((*(req_isp)).hw_update_data).frame_header_res_id) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle)))) {
                    __cam_isp_ctx_send_sof_timestamp_frame_header(ctx_isp, ((*(req_isp)).hw_update_data).frame_header_cpu_addr, (*(req)).request_id, (0 as u32));
                }
            }
        }
    } // label: check_deferred
    if (((*(req_isp)).num_acked) > ((*(req_isp)).num_fence_map_out)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request\0".as_ptr()) as *const u8), (2325 as i32), ((b"WARNING: req_id %lld num_acked %d > map_out %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req_isp)).num_acked, (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        { let mut __ret_warn_on: i32 = (((!((!((((*(req_isp)).num_acked) > ((*(req_isp)).num_fence_map_out))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_camera_c0_cam_isp_context_6();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    if (((*(req_isp)).num_acked) != ((*(req_isp)).num_fence_map_out)) {
        return rc;
    }
    rc = __cam_isp_ctx_handle_buf_done_for_req_list(ctx_isp, req);
    return rc;
    0 as i32
}

// source line 2336
unsafe extern "C" fn __cam_isp_handle_deferred_buf_done(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request, mut bubble_handling: bool, mut status: u32, mut event_cause: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut req_isp: *mut cam_isp_ctx_req = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2351 as i32), ((b"ctx[%u] link[0x%x] : Req %llu : Handling %d deferred buf_dones num_acked=%d, bubble_handling=%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, (*(req_isp)).num_deferred_acks, (*(req_isp)).num_acked, ((bubble_handling) as i32));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req_isp)).num_deferred_acks))) { break '__kf_loop_1; }
            j = (((*((*(req_isp)).deferred_fence_map_index).wrapping_offset((i) as isize))) as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2361 as i32), ((b"ctx[%u] link[0x%x] : Sync with status=%d, event_cause=%d: req %lld res 0x%x sync_id 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, status, event_cause, (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id);
 };
}
 };
            if ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id) == (((1 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2367 as i32), ((b"ctx[%u] link[0x%x] :  Deferred buf_done already signalled, req_id=%llu, j=%d, res=0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, j, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle);
 };
                continue '__kf_loop_1;
            }
            if (!(bubble_handling)) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2375 as i32), ((b"Unexpected Buf done for res=0x%x on ctx[%u] link[0x%x] for Req %llu, status=%d, possible bh delays\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, status);
 };
                rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, status, event_cause);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2384 as i32), ((b"ctx[%u] link[0x%x] : Sync signal for Req %llu, sync_id %d status=%d failed with rc = %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, status, rc);
 };
                } else {
                    { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id) > ((0 as i32))) {
                    rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, status, event_cause);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2400 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                    ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                }
            } else {
                { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_handle_deferred_buf_done\0".as_ptr()) as *const u8), (2413 as i32), ((b"ctx[%u] link[0x%x] : Req %llu : Handled %d deferred buf_dones num_acked=%d, num_fence_map_out=%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, (*(req_isp)).num_deferred_acks, (*(req_isp)).num_acked, (*(req_isp)).num_fence_map_out);
 };
}
 };
    (*(req_isp)).num_deferred_acks = (0 as u32);
    return rc;
}

// source line 2420
unsafe extern "C" fn __cam_isp_ctx_handle_deferred_buf_done_in_bubble(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut req_isp: *mut cam_isp_ctx_req = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    if ((*(req_isp)).num_deferred_acks) != 0 {
        rc = __cam_isp_handle_deferred_buf_done(ctx_isp, req, ((*(req_isp)).bubble_report) != 0, (((3 as i32)) as u32), (((52 as i32)) as u32));
    }
    if (((*(req_isp)).num_acked) > ((*(req_isp)).num_fence_map_out)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_deferred_buf_done_in_bubble\0".as_ptr()) as *const u8), (2441 as i32), ((b"WARNING: req_id %lld num_acked %d > map_out %d, ctx %u, link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req_isp)).num_acked, (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        { let mut __ret_warn_on: i32 = (((!((!((((*(req_isp)).num_acked) > ((*(req_isp)).num_fence_map_out))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_camera_c0_cam_isp_context_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    if (((*(req_isp)).num_acked) == ((*(req_isp)).num_fence_map_out)) {
        rc = __cam_isp_ctx_handle_buf_done_for_req_list(ctx_isp, req);
    }
    return rc;
}

// source line 2451
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_for_request_verify_addr(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32, mut verify_consumed_addr: bool, mut defer_buf_done: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut def_idx: i32 = 0 as i32;
    let mut not_found: bool = false;
    let mut duplicate_defer_buf_done: bool = false;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut handle_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cmp_addr: u32 = 0 as u32;
    let mut unhandled_done: cam_isp_hw_done_event_data = core::mem::zeroed::<cam_isp_hw_done_event_data>();
    let mut comp_grp: *mut cam_isp_context_comp_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut deferred_indx: u32 = 0 as u32;
    '__lbl_check_deferred: {
        rc = (0 as i32);
        not_found = ((0 as i32)) != 0;
        duplicate_defer_buf_done = ((0 as i32)) != 0;
        ctx = (*(ctx_isp)).base;
        cmp_addr = (0 as u32);
        unhandled_done = { let mut __init: cam_isp_hw_done_event_data = core::mem::zeroed();
__init.hw_type = (0 as u32);
__init };
        comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
        trace_cam_buf_done(((b"ISP\0".as_ptr()) as *const u8), ctx, req);
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2477 as i32), ((b"Enter with bubble_state %d, req_bubble_detected %d, ctx %u, link[0x%x]\0".as_ptr()) as *const u8), bubble_state, (((*(req_isp)).bubble_detected) as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        (unhandled_done).timestamp = (*(done)).timestamp;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
                if (((*(done)).resource_handle) == (((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle)) {
                    cmp_addr = (((if (((cam_smmu_is_expanded_memory()) as i32)) != 0 { (((*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32)) } else { (*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) })) as u32);
                    if (((!(verify_consumed_addr))) || ((((((verify_consumed_addr) as i32)) != 0) && ((((*(done)).last_consumed_addr) == (cmp_addr)))))) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
        if (((*(done)).hw_type) == ((((7 as i32)) as u32))) {
            comp_grp = (((((*(ctx_isp)).sfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
        } else {
            comp_grp = (((((*(ctx_isp)).vfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
        }
        if (!(!(comp_grp).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2499 as i32), ((b"comp_grp is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        if ((((i) as u32)) == ((*(req_isp)).num_fence_map_out)) {
            not_found = ((1 as i32)) != 0;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(comp_grp)).num_res))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(done)).resource_handle)) {
                        continue '__kf_loop_2;
                    }
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((((k) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_3; }
                            if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).resource_handle)) {
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if ((((k) as u32)) == ((*(req_isp)).num_fence_map_out)) {
                        if ((((j) as u32)) != ((((*(comp_grp)).num_res).wrapping_sub((((1 as i32)) as u32))))) {
                            continue '__kf_loop_2;
                        } else {
                            break '__kf_loop_2;
                        }
                    }
                    if (!(verify_consumed_addr)) {
                        not_found = ((0 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                    (*(done)).resource_handle = (*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize));
                    (*(done)).last_consumed_addr = (0 as u32);
                    (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                    (hw_cmd_args).cmd_type = (0 as u32);
                    (isp_hw_cmd_args).cmd_type = (((12 as i32)) as u32);
                    (isp_hw_cmd_args).cmd_data = ((done) as *mut core::ffi::c_void);
                    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2548 as i32), ((b"HW command failed, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        return rc;
                    }
                    cmp_addr = (((if (((cam_smmu_is_expanded_memory()) as i32)) != 0 { (((*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32)) } else { (*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) })) as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2560 as i32), ((b"Get res %s comp_grp_rec_idx:%d fence_map_idx:%d last_consumed_addr:0x%x cmp_addr:0x%x\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), j, k, (*(done)).last_consumed_addr, cmp_addr);
 };
}
 };
                    if (((*(done)).last_consumed_addr) == (cmp_addr)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2564 as i32), ((b"Consumed addr compare success for res:%s \0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle));
 };
}
 };
                        not_found = ((0 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
        }
        if not_found {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2583 as i32), ((b"BUF_DONE for res %s last_consumed_addr:0x%x not found in Req %lld \0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), (*(done)).last_consumed_addr, (*(req)).request_id);
 };
            (unhandled_done).hw_type = (*(done)).hw_type;
            (unhandled_done).resource_handle = (*(done)).resource_handle;
            (unhandled_done).comp_group_id = (*(done)).comp_group_id;
            (unhandled_done).last_consumed_addr = (*(done)).last_consumed_addr;
            break '__lbl_check_deferred;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(comp_grp)).num_res))) { break '__kf_loop_4; }
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_5; }
                        if (((((!(((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) && ((((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle))))) || (((((((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) != 0) && ((((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle))))) && ((((*((((&raw mut (*(comp_grp)).hw_ctxt_id)) as *mut u32)).wrapping_offset((i) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).hw_ctxt_id)))))) {
                            break '__kf_loop_5;
                        }
                    }
                }
                if ((((j) as u32)) == ((*(req_isp)).num_fence_map_out)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2617 as i32), ((b"BUF_DONE for res %s not active in Req %lld ctx %u, link[0x%x]\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((i) as isize))), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    continue '__kf_loop_4;
                }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id) == (((1 as i32)).wrapping_neg())) {
                    handle_type = __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle);
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2628 as i32), ((b"Duplicate BUF_DONE for req %lld : i=%d, j=%d, res=%s, ctx %u, link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, i, j, handle_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    trace_cam_log_event(((b"Duplicate BufDone\0".as_ptr()) as *const u8), handle_type, (*(req)).request_id, (((*(ctx)).ctx_id) as u64));
                    continue '__kf_loop_4;
                }
                if cam_presil_mode_enabled() {
                    rc = cam_presil_retrieve_buffers_from_packet(((*(req_isp)).hw_update_data).packet, (*(ctx)).img_iommu_hdl, ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle) as i32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2643 as i32), ((b"Failed to retrieve image buffers req_id:%d ctx_id:%u link[0x%x] bubble detected:%d rc:%d\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (((*(req_isp)).bubble_detected) as i32), rc);
 };
                        return rc;
                    }
                }
                if defer_buf_done {
                    deferred_indx = (*(req_isp)).num_deferred_acks;
                    duplicate_defer_buf_done = ((0 as i32)) != 0;
                    {
                        k = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((((k) as u32)) < ((*(req_isp)).num_deferred_acks))) { break '__kf_loop_6; }
                            def_idx = (((*((*(req_isp)).deferred_fence_map_index).wrapping_offset((k) as isize))) as i32);
                            if ((def_idx) == (j)) {
                                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2660 as i32), ((b"duplicate deferred ack for ctx[%u] link[0x%x] req %lld res 0x%x sync_id 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id);
 };
                                duplicate_defer_buf_done = ((1 as i32)) != 0;
                                break '__kf_loop_6;
                            }
                        }
                    }
                    if duplicate_defer_buf_done {
                        continue '__kf_loop_4;
                    }
                    if (((*(req_isp)).num_deferred_acks) == ((*(req_isp)).num_fence_map_out)) {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2673 as i32), ((b"WARNING: req_id %lld num_deferred_acks %d > map_out %d, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req_isp)).num_deferred_acks, (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        continue '__kf_loop_4;
                    }
                    (*((*(req_isp)).deferred_fence_map_index).wrapping_offset((deferred_indx) as isize)) = ((j) as u32);
                    { let __lp = ((&raw mut (*(req_isp)).num_deferred_acks)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2692 as i32), ((b"ctx[%u] link[0x%x]:Deferred buf done for %llu with bubble state %d recovery %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, bubble_state, (*(req_isp)).bubble_report);
 };
}
 };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2697 as i32), ((b"ctx[%u] link[0x%x]:Deferred info:num_acks=%d,fence_map_index=%d,resource_handle=0x%x,sync_id=%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req_isp)).num_deferred_acks, j, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id);
 };
}
 };
                    continue '__kf_loop_4;
                } else {
                    if (!((*(req_isp)).bubble_detected)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2707 as i32), ((b"Sync with success: req %lld res 0x%x %s fd 0x%x, ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        cam_smmu_buffer_tracker_buffer_putref(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).buffer_tracker);
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2719 as i32), ((b"Sync=%u for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        } else {
                            if ((*(req_isp)).num_deferred_acks) != 0 {
                                __cam_isp_handle_deferred_buf_done(ctx_isp, req, ((0 as i32)) != 0, (((2 as i32)) as u32), (((1 as i32)) as u32));
                            }
                        }
                        if ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id) > ((0 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2736 as i32), ((b"Sync with success: req %lld res 0x%x %s early_fd 0x%x, ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2744 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            }
                            ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                        }
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                    } else {
                        if (!(((*(req_isp)).bubble_report) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2761 as i32), ((b"Sync with failure: req %lld res 0x%x %s fd 0x%x, ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            cam_smmu_buffer_tracker_buffer_putref(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).buffer_tracker);
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2773 as i32), ((b"Sync:%u for req:%llu failed with rc:%d,ctx:%u,link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            } else {
                                if ((*(req_isp)).num_deferred_acks) != 0 {
                                    __cam_isp_handle_deferred_buf_done(ctx_isp, req, ((0 as i32)) != 0, (((3 as i32)) as u32), (((52 as i32)) as u32));
                                }
                            }
                            if ((((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id) > ((0 as i32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2790 as i32), ((b"Sync with failure: req %lld res 0x%x %s early_fd 0x%x, ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2798 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                }
                                ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                            }
                            ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                        } else {
                            { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2819 as i32), ((b"buf done with bubble state %d recovery %d for req %lld, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), bubble_state, (*(req_isp)).bubble_report, (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            if ((*(req_isp)).num_deferred_acks) != 0 {
                                __cam_isp_handle_deferred_buf_done(ctx_isp, req, ((1 as i32)) != 0, (((3 as i32)) as u32), (((52 as i32)) as u32));
                            }
                            if (((*(req_isp)).num_acked) == ((*(req_isp)).num_fence_map_out)) {
                                rc = __cam_isp_ctx_handle_buf_done_for_req_list(ctx_isp, req);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2833 as i32), ((b"Error in buf done for req = %llu with rc = %d, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                }
                                return rc;
                            }
                            continue '__kf_loop_4;
                        }
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2842 as i32), ((b"req %lld, reset sync id 0x%x ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (!((rc) != 0)) {
                    { let __lp = ((&raw mut (*(req_isp)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                if ((((((*(ctx_isp)).use_frame_header_ts) as i32)) != 0) && (((((*(req_isp)).hw_update_data).frame_header_res_id) == (((*((*(req_isp)).fence_map_out).wrapping_offset((j) as isize))).resource_handle)))) {
                    __cam_isp_ctx_send_sof_timestamp_frame_header(ctx_isp, ((*(req_isp)).hw_update_data).frame_header_cpu_addr, (*(req)).request_id, (0 as u32));
                }
            }
        }
    } // label: check_deferred
    if (((((unhandled_done).resource_handle) > ((0 as u32)))) && ((!(defer_buf_done)))) {
        __cam_isp_ctx_check_deferred_buf_done(ctx_isp, (((&raw mut (unhandled_done))) as *mut cam_isp_hw_done_event_data), bubble_state);
    }
    if (((*(req_isp)).num_acked) > ((*(req_isp)).num_fence_map_out)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done_for_request_verify_addr\0".as_ptr()) as *const u8), (2866 as i32), ((b"WARNING: req_id %lld num_acked %d > map_out %d, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, (*(req_isp)).num_acked, (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    if (((*(req_isp)).num_acked) != ((*(req_isp)).num_fence_map_out)) {
        return rc;
    }
    rc = __cam_isp_ctx_handle_buf_done_for_req_list(ctx_isp, req);
    return rc;
    0 as i32
}

// source line 2876
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done(mut ctx_isp: *mut cam_isp_context, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut done_next_req: cam_isp_hw_done_event_data = { let mut __init: cam_isp_hw_done_event_data = core::mem::zeroed();
__init.hw_type = (0 as u32);
__init };
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done\0".as_ptr()) as *const u8), (2888 as i32), ((b"Buf done with no active request, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return (0 as i32);
    }
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    rc = __cam_isp_ctx_handle_buf_done_for_request(ctx_isp, req, done, bubble_state, (((&raw mut (done_next_req))) as *mut cam_isp_hw_done_event_data));
    if ((done_next_req).resource_handle) != 0 {
        let mut unhandled_res: cam_isp_hw_done_event_data = { let mut __init: cam_isp_hw_done_event_data = core::mem::zeroed();
__init.hw_type = (0 as u32);
__init };
        let mut next_req: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        if (((*(next_req)).request_id) != ((*(req)).request_id)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done\0".as_ptr()) as *const u8), (2917 as i32), ((b"Unhandled bufdone resources for req %lld,trying next request %lld,ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, (*(next_req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            __cam_isp_ctx_handle_buf_done_for_request(ctx_isp, next_req, (((&raw mut (done_next_req))) as *mut cam_isp_hw_done_event_data), bubble_state, (((&raw mut (unhandled_res))) as *mut cam_isp_hw_done_event_data));
            if (((unhandled_res).resource_handle) == ((0 as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_handle_buf_done\0".as_ptr()) as *const u8), (2926 as i32), ((b"BUF Done event handed for next request %lld, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(next_req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_buf_done\0".as_ptr()) as *const u8), (2930 as i32), ((b"BUF Done not handled for next request %lld, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(next_req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
        } else {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done\0".as_ptr()) as *const u8), (2934 as i32), ((b"Req %lld only active request, spurious buf_done rxd, ctx_idx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    }
    return rc;
}

// source line 2941
unsafe extern "C" fn __cam_isp_ctx_buf_done_match_req(mut ctx_isp: *mut cam_isp_context, mut req: *mut cam_ctx_request, mut done: *mut cam_isp_hw_done_event_data, mut irq_delay_detected: *mut bool) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut match_count: u32 = (0 as u32);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut cmp_addr: u32 = (0 as u32);
    let mut comp_grp: *mut cam_isp_context_comp_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    if (((*(done)).hw_type) == ((((7 as i32)) as u32))) {
        comp_grp = (((((*(ctx_isp)).sfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
    } else {
        comp_grp = (((((*(ctx_isp)).vfe_bus_comp_grp).wrapping_offset(((*(done)).comp_group_id) as isize))) as *mut cam_isp_context_comp_record);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
            cmp_addr = (((if (((cam_smmu_is_expanded_memory()) as i32)) != 0 { (((*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32)) } else { (*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) })) as u32);
            if (((((*(done)).resource_handle) == (((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle))) && ((((*(done)).last_consumed_addr) == (cmp_addr)))) {
                { let __old = match_count; let __nv = (__old).wrapping_add(1); match_count = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) == ((*(req_isp)).num_fence_map_out)) {
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*(comp_grp)).num_res))) { break '__kf_loop_2; }
                if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(done)).resource_handle)) {
                    continue '__kf_loop_2;
                }
                {
                    k = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((((k) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_3; }
                        if (((*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize))) == (((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).resource_handle)) {
                            break '__kf_loop_3;
                        }
                    }
                }
                if ((((k) as u32)) == ((*(req_isp)).num_fence_map_out)) {
                    if ((((j) as u32)) != ((((*(comp_grp)).num_res).wrapping_sub((((1 as i32)) as u32))))) {
                        continue '__kf_loop_2;
                    } else {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (2993 as i32), ((b"not in this group and exit.\0".as_ptr()) as *const u8));
 };
                        break '__kf_loop_2;
                    }
                }
                (*(done)).resource_handle = (*((((&raw mut (*(comp_grp)).res_id)) as *mut u32)).wrapping_offset((j) as isize));
                (*(done)).last_consumed_addr = (0 as u32);
                (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((12 as i32)) as u32);
                (isp_hw_cmd_args).cmd_data = ((done) as *mut core::ffi::c_void);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (3016 as i32), ((b"HW command failed, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                }
                cmp_addr = (((if (((cam_smmu_is_expanded_memory()) as i32)) != 0 { (((*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32)) } else { (*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((k) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) })) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (3026 as i32), ((b"Get res %s last_consumed_addr:0x%x, cmp_addr:0x%x\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), cmp_addr, (*(done)).last_consumed_addr);
 };
}
 };
                if (((*(done)).last_consumed_addr) == (cmp_addr)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (3030 as i32), ((b"Consumed addr compare success for res:%s \0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle));
 };
}
 };
                    { let __old = match_count; let __nv = (__old).wrapping_add(1); match_count = __nv; __old };
                    break '__kf_loop_2;
                }
            }
        }
    }
    if ((match_count) > ((0 as u32))) {
        (*(irq_delay_detected)) = ((1 as i32)) != 0;
    } else {
        (*(irq_delay_detected)) = ((0 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (3047 as i32), ((b"buf done num handles %d [%s] match count %d for next req:%lld\0".as_ptr()) as *const u8), (*(done)).resource_handle, __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, (*(done)).resource_handle), match_count, (*(req)).request_id);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_buf_done_match_req\0".as_ptr()) as *const u8), (3049 as i32), ((b"irq_delay_detected %d\0".as_ptr()) as *const u8), (((*(irq_delay_detected))) as i32));
 };
}
 };
}

// source line 3052
unsafe extern "C" fn __cam_isp_ctx_try_buf_done_process_for_active_request(mut deferred_ack_start_idx: u32, mut ctx_isp: *mut cam_isp_context, mut deferred_req: *mut cam_ctx_request) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut deferred_map_idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut curr_active_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut curr_active_isp_req: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut deferred_isp_req: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        return;
    }
    curr_active_req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    curr_active_isp_req = (((*(curr_active_req)).req_priv) as *mut cam_isp_ctx_req);
    deferred_isp_req = (((*(deferred_req)).req_priv) as *mut cam_isp_ctx_req);
    {
        i = ((deferred_ack_start_idx) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(deferred_isp_req)).num_deferred_acks))) { break '__kf_loop_1; }
            deferred_map_idx = (((*((*(deferred_isp_req)).deferred_fence_map_index).wrapping_offset((i) as isize))) as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(curr_active_isp_req)).num_fence_map_out))) { break '__kf_loop_2; }
                    if ((((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).resource_handle) != (((*((*(deferred_isp_req)).fence_map_out).wrapping_offset((deferred_map_idx) as isize))).resource_handle)) {
                        continue '__kf_loop_2;
                    }
                    if ((((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).sync_id) == (((1 as i32)).wrapping_neg())) {
                        break '__kf_loop_2;
                    }
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_try_buf_done_process_for_active_request\0".as_ptr()) as *const u8), (3092 as i32), ((b"Processing delayed buf done req: %llu bubble_detected: %s res: 0x%x fd: 0x%x early_fd: 0x%x, ctx: %u link: 0x%x [deferred req: %llu last applied: %llu]\0".as_ptr()) as *const u8), (*(curr_active_req)).request_id, (if ((((*(curr_active_isp_req)).bubble_detected) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).resource_handle, ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).sync_id, ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(deferred_req)).request_id, (*(ctx_isp)).last_applied_req_id);
 };
                    if (!((*(curr_active_isp_req)).bubble_detected)) {
                        rc = cam_sync_signal(((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_try_buf_done_process_for_active_request\0".as_ptr()) as *const u8), (3104 as i32), ((b"Sync: %d for req: %llu failed with rc: %d, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).sync_id, (*(curr_active_req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                        ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                        if ((((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id) > ((0 as i32))) {
                            rc = cam_sync_signal(((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (((2 as i32)) as u32), (((1 as i32)) as u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_try_buf_done_process_for_active_request\0".as_ptr()) as *const u8), (3118 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id, (*(curr_active_req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            }
                            ((*((*(curr_active_isp_req)).fence_map_out).wrapping_offset((j) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                        }
                    }
                    { let __lp = ((&raw mut (*(curr_active_isp_req)).num_acked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_loop_2;
                }
            }
        }
    }
}

// source line 3131
unsafe extern "C" fn __cam_isp_ctx_check_deferred_buf_done(mut ctx_isp: *mut cam_isp_context, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut curr_num_deferred: u32 = (0 as u32);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_in_pending_wait_list: bool = ((0 as i32)) != 0;
    if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        curr_num_deferred = (*(req_isp)).num_deferred_acks;
        req_in_pending_wait_list = ((1 as i32)) != 0;
        if (((*(ctx_isp)).last_applied_req_id) != ((*(ctx_isp)).last_bufdone_err_apply_req_id)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_check_deferred_buf_done\0".as_ptr()) as *const u8), (3157 as i32), ((b"Trying to find buf done with req in wait list, req %llu last apply id:%lld last err id:%lld curr_num_deferred: %u, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).last_bufdone_err_apply_req_id, curr_num_deferred, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            (*(ctx_isp)).last_bufdone_err_apply_req_id = (*(ctx_isp)).last_applied_req_id;
        }
        rc = __cam_isp_ctx_handle_buf_done_for_request_verify_addr(ctx_isp, req, done, bubble_state, ((1 as i32)) != 0, ((1 as i32)) != 0);
        if (((*(req_isp)).num_deferred_acks) > (curr_num_deferred)) {
            __cam_isp_ctx_try_buf_done_process_for_active_request(curr_num_deferred, ctx_isp, req);
        }
    } else {
        if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            curr_num_deferred = (*(req_isp)).num_deferred_acks;
            req_in_pending_wait_list = ((1 as i32)) != 0;
            if (((*(ctx_isp)).last_applied_req_id) != ((*(ctx_isp)).last_bufdone_err_apply_req_id)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_check_deferred_buf_done\0".as_ptr()) as *const u8), (3194 as i32), ((b"Trying to find buf done with req in pending list, req %llu last apply id:%lld last err id:%lld curr_num_deferred: %u, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).last_bufdone_err_apply_req_id, curr_num_deferred, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                (*(ctx_isp)).last_bufdone_err_apply_req_id = (*(ctx_isp)).last_applied_req_id;
            }
            rc = __cam_isp_ctx_handle_buf_done_for_request_verify_addr(ctx_isp, req, done, bubble_state, ((1 as i32)) != 0, ((1 as i32)) != 0);
            if (((*(req_isp)).num_deferred_acks) > (curr_num_deferred)) {
                __cam_isp_ctx_try_buf_done_process_for_active_request(curr_num_deferred, ctx_isp, req);
            }
        }
    }
    if (((!(req_in_pending_wait_list))) && ((((*(ctx_isp)).last_applied_req_id) != ((*(ctx_isp)).last_bufdone_err_apply_req_id)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_check_deferred_buf_done\0".as_ptr()) as *const u8), (3219 as i32), ((b"Bufdone without active request bubble_state=%d last_applied_req_id:%lld,ctx:%u link:0x%x\0".as_ptr()) as *const u8), bubble_state, (*(ctx_isp)).last_applied_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        (*(ctx_isp)).last_bufdone_err_apply_req_id = (*(ctx_isp)).last_applied_req_id;
    }
    return rc;
}

// source line 3227
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_verify_addr(mut ctx_isp: *mut cam_isp_context, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut irq_delay_detected: bool = ((0 as i32)) != 0;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut next_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        return __cam_isp_ctx_check_deferred_buf_done(ctx_isp, done, bubble_state);
    }
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    if (((*(ctx_isp)).active_req_cnt) > ((1 as i32))) {
        next_req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        if (((*(next_req)).request_id) != ((*(req)).request_id)) {
            __cam_isp_ctx_buf_done_match_req(ctx_isp, next_req, done, (((&raw mut (irq_delay_detected))) as *mut bool));
        } else {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_buf_done_verify_addr\0".as_ptr()) as *const u8), (3254 as i32), ((b"Req %lld only active request, spurious buf_done rxd, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    }
    rc = __cam_isp_ctx_handle_buf_done_for_request_verify_addr(ctx_isp, req, done, bubble_state, (!(irq_delay_detected)), ((0 as i32)) != 0);
    if (((!((rc) != 0))) && ((((irq_delay_detected) as i32)) != 0)) {
        rc = __cam_isp_ctx_handle_buf_done_for_request_verify_addr(ctx_isp, next_req, done, bubble_state, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 3277
unsafe extern "C" fn __cam_isp_ctx_handle_buf_done_in_activated_state(mut ctx_isp: *mut cam_isp_context, mut done: *mut cam_isp_hw_done_event_data, mut bubble_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((((*(ctx_isp)).support_consumed_addr) as i32)) != 0) && ((!((*(done)).is_early_done)))) {
        rc = __cam_isp_ctx_handle_buf_done_verify_addr(ctx_isp, done, bubble_state);
    } else {
        rc = __cam_isp_ctx_handle_buf_done(ctx_isp, done, bubble_state);
    }
    return rc;
}

// source line 3294
unsafe extern "C" fn __cam_isp_ctx_apply_pending_req(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut prev_applied_req: i64 = 0 as i64;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut cfg: cam_hw_config_args = core::mem::zeroed::<cam_hw_config_args>();
    '__lbl_end: {
        rc = (0 as i32);
        ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
        ctx_isp = ((r#priv) as *mut cam_isp_context);
        cfg = { let mut __init: cam_hw_config_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        if (!(!(ctx_isp).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8), (3306 as i32), ((b"Invalid ctx_isp:%pK\0".as_ptr()) as *const u8), ctx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ctx = (*(ctx_isp)).base;
        if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8), (3315 as i32), ((b"No pending requests to apply, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (*(ctx_isp)).vfps_aux_context {
            if (((*(ctx_isp)).substate_activated) == ((((1 as i32)) as u32))) {
                break '__lbl_end;
            }
            if (((*(ctx_isp)).active_req_cnt) >= ((1 as i32))) {
                break '__lbl_end;
            }
        } else {
            if (((((((*(ctx)).state) != ((((5 as i32)) as u32)))) || ((!((atomic_read((((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t)) as *const atomic_t))) != 0))))) || ((((*(ctx_isp)).substate_activated) == ((((1 as i32)) as u32))))) {
                break '__lbl_end;
            }
            if (((*(ctx_isp)).active_req_cnt) >= ((2 as i32))) {
                break '__lbl_end;
            }
        }
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8), (3343 as i32), ((b"Apply request %lld in substate %d ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).substate_activated, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        (cfg).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (cfg).request_id = (*(req)).request_id;
        (cfg).hw_update_entries = (*(req_isp)).cfg;
        (cfg).num_hw_update_entries = (*(req_isp)).num_cfg;
        (cfg).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
        if (*(ctx_isp)).vfps_aux_context {
            (cfg).init_packet = ((1 as i32)) != 0;
        }
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (0 as i32));
        (*(ctx_isp)).substate_activated = (((1 as i32)) as u32);
        prev_applied_req = (*(ctx_isp)).last_applied_req_id;
        (*(ctx_isp)).last_applied_req_id = (((*(req)).request_id) as i64);
        atomic_set((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t), (1 as i32));
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head));
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_config).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_config_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8), (3377 as i32), ((b"Can not apply the configuration,ctx: %u,link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            (*(ctx_isp)).substate_activated = (0 as u32);
            (*(ctx_isp)).last_applied_req_id = prev_applied_req;
            atomic_set((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t), (0 as i32));
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        } else {
            atomic_set((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t), (0 as i32));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_pending_req\0".as_ptr()) as *const u8), (3393 as i32), ((b"New substate state %d, applied req %lld, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (1 as i32), (*(ctx_isp)).last_applied_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((1 as i32)) as u32), (*(req)).request_id);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3404
unsafe extern "C" fn __cam_isp_ctx_schedule_apply_req(mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut task: *mut crm_workq_task = cam_req_mgr_workq_get_task((*(ctx_isp)).workq);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_schedule_apply_req\0".as_ptr()) as *const u8), (3412 as i32), ((b"No task for worker\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(task)).process_cb = Some(__cam_isp_ctx_apply_pending_req);
    rc = cam_req_mgr_workq_enqueue_task(task, ((ctx_isp) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_schedule_apply_req\0".as_ptr()) as *const u8), (3419 as i32), ((b"Failed to schedule task rc:%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 3424
unsafe extern "C" fn __cam_isp_ctx_offline_epoch_in_activated_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut request_id: u64 = (0 as u64);
    atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (1 as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_offline_epoch_in_activated_state\0".as_ptr()) as *const u8), (3434 as i32), ((b"SOF frame %lld ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_offline_epoch_in_activated_state\0".as_ptr()) as *const u8), (3443 as i32), ((b"Active list empty on ctx:%u link:0x%x - EPOCH serviced before RUP\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    } else {
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                    request_id = (*(req)).request_id;
                    (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                    break '__kf_loop_1;
                }
            }
        }
    }
    __cam_isp_ctx_schedule_apply_req(ctx_isp);
    if (request_id) != 0 {
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
    }
    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((4 as i32)) as u32), request_id);
    return (0 as i32);
}

// source line 3470
unsafe extern "C" fn __cam_isp_ctx_reg_upd_in_epoch_bubble_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (((*(ctx_isp)).frame_id) == ((((1 as i32)) as u64))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reg_upd_in_epoch_bubble_state\0".as_ptr()) as *const u8), (3479 as i32), ((b"Reg update in Substate[%s] for early PCR\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated));
 };
}
 };
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            if ((*(req)).request_id) != 0 {
                (*(ctx_isp)).reported_req_id = (((*(req)).request_id) as i64);
            }
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, (*(req)).request_id, (0 as u32));
        }
    } else {
        if (!((atomic_read((((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            atomic_set((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t), (1 as i32));
        }
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_reg_upd_in_epoch_bubble_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_reg_upd_in_epoch_bubble_state\0".as_ptr()) as *const u8), (3501 as i32), ((b"ctx:%u Unexpected regupdate in activated Substate[%s] for frame_id:%lld\0".as_ptr()) as *const u8), ((b"last_applied_default:%d, unserved_rup:%d\0".as_ptr()) as *mut u8), (*((*(ctx_isp)).base)).ctx_id, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx_isp)).frame_id, atomic_read((((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t)) as *const atomic_t)));
 };
 };
        atomic_set((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t), (0 as i32));
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, (0 as u64), (0 as u32));
    }
    return (0 as i32);
}

// source line 3511
unsafe extern "C" fn __cam_isp_ctx_reg_upd_in_applied_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut request_id: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        ctx = (*(ctx_isp)).base;
        request_id = (0 as u64);
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (3522 as i32), ((b"Reg upd ack with no waiting request, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        if (((*(req_isp)).num_fence_map_out) != ((0 as u32))) {
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            request_id = (*(req)).request_id;
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (3536 as i32), ((b"move request %lld to active list(cnt = %d), ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            __cam_isp_ctx_update_event_record(ctx_isp, (((3 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } else {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (3545 as i32), ((b"move active request %lld to free list(cnt = %d), ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        }
        (*(ctx_isp)).substate_activated = (((2 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (3555 as i32), ((b"next Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (request_id) != 0 {
            (*(ctx_isp)).reported_req_id = ((request_id) as i64);
        }
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((2 as i32)) as u32), request_id);
    } // label: end
    return rc;
    0 as i32
}

// source line 3570
unsafe extern "C" fn __cam_isp_ctx_notify_sof_in_activated_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut request_id: u64 = 0 as u64;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut last_cdm_done_req: u64 = 0 as u64;
    let mut epoch_done_event_data: *mut cam_isp_hw_epoch_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_epoch_event_data);
    '__lbl_notify_only: {
        rc = (0 as i32);
        request_id = (0 as u64);
        ctx = (*(ctx_isp)).base;
        last_cdm_done_req = (0 as u64);
        epoch_done_event_data = ((evt_data) as *mut cam_isp_hw_epoch_event_data);
        if (!(!(evt_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3585 as i32), ((b"invalid event data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(ctx_isp)).frame_id_meta = (*(epoch_done_event_data)).frame_id_meta;
        if (atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3595 as i32), ((b"No available active req in bubble, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
                (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            if (((*(ctx_isp)).last_sof_timestamp) == ((*(ctx_isp)).sof_timestamp_val)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3606 as i32), ((b"Tasklet delay detected! Bubble frame check skipped, sof_timestamp: %lld, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                break '__lbl_notify_only;
            }
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (((((*(ctx_isp)).bubble_frame_cnt) >= ((((1 as i32)) as u32)))) && (((((*(req_isp)).bubble_detected) as i32)) != 0)) {
                (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((6 as i32)) as u32);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3626 as i32), ((b"HW command failed, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    return rc;
                }
                last_cdm_done_req = ((isp_hw_cmd_args).u).last_cdm_done;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3632 as i32), ((b"last_cdm_done req: %d, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), last_cdm_done_req, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if ((last_cdm_done_req) >= ((*(req)).request_id)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3637 as i32), ((b"invalid sof event data CDM cb detected for req: %lld, possible buf_done delay, waiting for buf_done, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3642 as i32), ((b"CDM callback not happened for req: %lld, possible CDM stuck or workqueue delay, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(req_isp)).num_acked = (0 as u32);
                    (*(req_isp)).num_deferred_acks = (0 as u32);
                    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
                    (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
                    (*(req_isp)).cdm_reset_before_apply = ((1 as i32)) != 0;
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
                    { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3655 as i32), ((b"Move active req: %lld to pending list(cnt = %d) [bubble re-apply], ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                }
            } else {
                if (*(req_isp)).bubble_detected {
                    { let __lp = ((&raw mut (*(ctx_isp)).bubble_frame_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3662 as i32), ((b"Waiting on bufdone for bubble req: %lld, since frame_cnt = %lld, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).bubble_frame_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_sof_in_activated_state\0".as_ptr()) as *const u8), (3665 as i32), ((b"Delayed bufdone for req: %lld, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                }
            }
        }
    } // label: notify_only
    if (((*(ctx_isp)).active_req_cnt) <= ((2 as i32))) {
        __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
        {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                if (((!((*(req_isp)).bubble_detected))) && ((((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))))) {
                    request_id = (*(req)).request_id;
                    __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    break '__kf_loop_1;
                }
            }
        }
        if (((*(ctx_isp)).substate_activated) == ((((3 as i32)) as u32))) {
            request_id = (0 as u64);
        }
        if ((request_id) != ((0 as u64))) {
            (*(ctx_isp)).reported_req_id = ((request_id) as i64);
        }
        cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((((1 as i32)).wrapping_neg()) as u64), ((1 as i32)).wrapping_neg(), (2 as i32));
        if ((request_id) == ((0 as u64))) {
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        }
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((4 as i32)) as u32), request_id);
    }
    (*(ctx_isp)).last_sof_timestamp = (*(ctx_isp)).sof_timestamp_val;
    return (0 as i32);
    0 as i32
}

// source line 3714
unsafe extern "C" fn __cam_isp_ctx_notify_eof_in_activated_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut last_cdm_done_req: u64 = (0 as u64);
    rc = __cam_isp_ctx_get_cdm_done_timestamp(ctx, (((&raw mut (last_cdm_done_req))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_eof_in_activated_state\0".as_ptr()) as *const u8), (3725 as i32), ((b"ctx:%u link: 0x%x Failed to get timestamp from HW\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((((1 as i32)).wrapping_neg()) as u64), ((1 as i32)).wrapping_neg(), (1 as i32));
    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((11 as i32)) as u32), last_cdm_done_req);
    rc = __cam_isp_ctx_notify_trigger_util((2 as i32), ctx_isp);
    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((6 as i32)) as u32), (0 as u64));
    return rc;
}

// source line 3740
unsafe extern "C" fn __cam_isp_ctx_reg_upd_in_hw_error(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    (*(ctx_isp)).substate_activated = (0 as u32);
    return (0 as i32);
}

// source line 3747
unsafe extern "C" fn __cam_isp_ctx_sof_in_activated_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut request_id: u64 = (0 as u64);
    (*(ctx_isp)).last_sof_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                request_id = (*(req)).request_id;
                break '__kf_loop_1;
            }
        }
    }
    if ((request_id) == ((0 as u64))) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        if !(req).is_null() {
            request_id = (*(req)).request_id;
        }
    }
    if (!(!(evt_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_sof_in_activated_state\0".as_ptr()) as *const u8), (3780 as i32), ((b"in valid sof event data, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
    cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), request_id, ((1 as i32)).wrapping_neg(), (0 as i32));
    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((3 as i32)) as u32), request_id);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_sof_in_activated_state\0".as_ptr()) as *const u8), (3795 as i32), ((b"frame id:%lld timestamp sof:0x%llx boot:0x%llx, ctx:%u, request:%llu, link:0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx_isp)).boot_timestamp, (*(ctx)).ctx_id, request_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 3800
unsafe extern "C" fn __cam_isp_ctx_reg_upd_in_sof(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_end: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        ctx = (*(ctx_isp)).base;
        if (((((*(ctx)).state) != ((((5 as i32)) as u32)))) && ((((*(ctx_isp)).frame_id) > ((((1 as i32)) as u64))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reg_upd_in_sof\0".as_ptr()) as *const u8), (3809 as i32), ((b"invalid RUP\0".as_ptr()) as *const u8));
 };
}
 };
            break '__lbl_end;
        }
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (((*(req_isp)).num_fence_map_out) == ((*(req_isp)).num_acked)) {
                __cam_isp_ctx_move_req_to_free_list(ctx, req);
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reg_upd_in_sof\0".as_ptr()) as *const u8), (3828 as i32), ((b"receive rup in unexpected state, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
        } else {
            if (!((atomic_read((((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                atomic_set((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t), (1 as i32));
            }
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_reg_upd_in_sof\0".as_ptr()) as *const u8), (3837 as i32), ((b"Received a unserved rup ctx:%u link: 0x%x, last_applied_default:%d, unserved_rup:%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, atomic_read((((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t)) as *const atomic_t)));
 };
            atomic_set((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t), (0 as i32));
        }
        if ((req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request))) {
            __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((2 as i32)) as u32), (*(req)).request_id);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3850
unsafe extern "C" fn __cam_isp_ctx_epoch_in_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut request_id: u64 = 0 as u64;
    let mut wait_req_cnt: u32 = 0 as u32;
    let mut sof_event_status: u32 = 0 as u32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut epoch_done_event_data: *mut cam_isp_hw_epoch_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_epoch_event_data);
    let mut irq_ops: *mut cam_isp_ctx_irq_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_irq_ops);
    '__lbl_end: {
        request_id = (0 as u64);
        wait_req_cnt = (0 as u32);
        sof_event_status = (0 as u32);
        ctx = (*(ctx_isp)).base;
        epoch_done_event_data = ((evt_data) as *mut cam_isp_hw_epoch_event_data);
        if (!(!(evt_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3864 as i32), ((b"invalid event data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ctx_isp)).bubble_recover_dis) as i32)) != 0) && ((!((*(ctx_isp)).sfe_en)))) {
            if (atomic_read((((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3871 as i32), ((b"Processed a unserved rup, ctx:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                __cam_isp_ctx_reg_upd_in_applied_state(ctx_isp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                irq_ops = (((((*(ctx_isp)).substate_machine_irq).wrapping_offset(((*(ctx_isp)).substate_activated) as isize))) as *mut cam_isp_ctx_irq_ops);
                if ((*((((&raw mut (*(irq_ops)).irq_ops)) as *mut Option<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>)).wrapping_offset(((3 as i32)) as isize))).is_some() {
                    (((*((((&raw mut (*(irq_ops)).irq_ops)) as *mut Option<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>)).wrapping_offset(((3 as i32)) as isize))).unwrap_unchecked())(ctx_isp, evt_data);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3882 as i32), ((b"No handle function for Substate[%s], evt id %d, ctx:%u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (3 as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                }
                atomic_set((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t), (0 as i32));
            } else {
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3885 as i32), ((b"Bubble Recovery Disabled\0".as_ptr()) as *const u8));
 };
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, (0 as u64), (0 as u32));
            }
            return (0 as i32);
        }
        (*(ctx_isp)).frame_id_meta = (*(epoch_done_event_data)).frame_id_meta;
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3898 as i32), ((b"Ctx:%u link: 0x%x No wait request\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx_isp)).substate_activated = (0 as u32);
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__lbl_end;
        }
        if (((*(ctx_isp)).last_applied_jiffies) >= ((*(ctx_isp)).last_sof_jiffies)) {
            {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    { let __old = wait_req_cnt; let __nv = (__old).wrapping_add(1); wait_req_cnt = __nv; __old };
                }
            }
            if ((wait_req_cnt) == ((((1 as i32)) as u32))) {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                request_id = (*(req)).request_id;
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3924 as i32), ((b"ctx:%d Don't report the bubble for req:%lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, request_id);
 };
                break '__lbl_end;
            }
        }
        (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
        (*(req_isp)).reapply_type = (((2 as i32)) as u32);
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3941 as i32), ((b"ctx:%u link: 0x%x Report Bubble flag %d req id:%lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req_isp)).bubble_report, (*(req)).request_id);
 };
 };
        if ((*(req_isp)).bubble_report) != 0 {
            __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((1 as i32)) as u32), (*(req)).request_id, ctx_isp);
            trace_cam_log_event(((b"Bubble\0".as_ptr()) as *const u8), ((b"Rcvd epoch in applied state\0".as_ptr()) as *const u8), (*(req)).request_id, (((*(ctx)).ctx_id) as u64));
        } else {
            (*(req_isp)).bubble_report = (0 as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3951 as i32), ((b"Skip bubble recovery for req %lld ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            if (((*(ctx_isp)).active_req_cnt) <= ((1 as i32))) {
                __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
            }
        }
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
        { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3965 as i32), ((b"move request %lld to active list(cnt = %d), ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        __cam_isp_ctx_handle_deferred_buf_done_in_bubble(ctx_isp, req);
        __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                if (((!(((*(req_isp)).bubble_report) != 0))) && ((((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))))) {
                    request_id = (*(req)).request_id;
                    (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (3993 as i32), ((b"ctx %u link: 0x%x reported_req_id update to %lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).reported_req_id);
 };
}
 };
                    break '__kf_loop_2;
                }
            }
        }
        if ((((request_id) != ((0 as u64)))) && (((((*(req_isp)).bubble_detected) as i32)) != 0)) {
            sof_event_status = (((1 as i32)) as u32);
        }
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, (0 as u64), sof_event_status);
        cam_req_mgr_debug_delay_detect();
        trace_cam_delay_detect(((b"ISP\0".as_ptr()) as *const u8), ((b"bubble epoch_in_applied\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).session_hdl, (255 as i32));
    } // label: end
    if ((request_id) == ((0 as u64))) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((4 as i32)) as u32), (*(req)).request_id);
    } else {
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((4 as i32)) as u32), request_id);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_applied\0".as_ptr()) as *const u8), (4022 as i32), ((b"next Substate[%s], ctx_idx: %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return (0 as i32);
    0 as i32
}

// source line 4026
unsafe extern "C" fn __cam_isp_ctx_buf_done_in_sof(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (0 as u32));
    return rc;
}

// source line 4037
unsafe extern "C" fn __cam_isp_ctx_buf_done_in_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (0 as u32));
    return rc;
}

// source line 4049
unsafe extern "C" fn __cam_isp_ctx_sof_in_epoch(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (!(!(evt_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_sof_in_epoch\0".as_ptr()) as *const u8), (4058 as i32), ((b"in valid sof event data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx_isp)).last_sof_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    if (atomic_read((((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_sof_in_epoch\0".as_ptr()) as *const u8), (4066 as i32), ((b"Apply is in progress at the time of SOF, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        (*(ctx_isp)).substate_activated = (0 as u32);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_sof_in_epoch\0".as_ptr()) as *const u8), (4074 as i32), ((b"Still need to wait for the buf done, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    if !(req).is_null() {
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((3 as i32)) as u32), (*(req)).request_id);
    }
    if (((*(ctx_isp)).frame_id) == ((((1 as i32)) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_sof_in_epoch\0".as_ptr()) as *const u8), (4088 as i32), ((b"First SOF in EPCR ctx:%u link: 0x%x frame_id:%lld next substate %s\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).frame_id, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated));
 };
    }
    cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(req)).request_id, ((1 as i32)).wrapping_neg(), (0 as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_sof_in_epoch\0".as_ptr()) as *const u8), (4096 as i32), ((b"SOF in epoch ctx:%u link: 0x%x frame_id:%lld next substate:%s\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).frame_id, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated));
 };
}
 };
    return rc;
}

// source line 4101
unsafe extern "C" fn __cam_isp_ctx_buf_done_in_epoch(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (0 as u32));
    return rc;
}

// source line 4112
unsafe extern "C" fn __cam_isp_ctx_buf_done_in_bubble(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (((1 as i32)) as u32));
    return rc;
}

// source line 4123
unsafe extern "C" fn __cam_isp_ctx_epoch_in_bubble_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut request_id: u64 = 0 as u64;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut epoch_done_event_data: *mut cam_isp_hw_epoch_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_epoch_event_data);
    '__lbl_end: {
        request_id = (0 as u64);
        ctx = (*(ctx_isp)).base;
        epoch_done_event_data = ((evt_data) as *mut cam_isp_hw_epoch_event_data);
        if (!(!(evt_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4135 as i32), ((b"invalid event data, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(ctx_isp)).frame_id_meta = (*(epoch_done_event_data)).frame_id_meta;
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4152 as i32), ((b"ctx:%u link: 0x%x No pending request.\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
            break '__lbl_end;
        }
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4166 as i32), ((b"Ctx:%u link: 0x%x Report Bubble flag %d req id:%lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req_isp)).bubble_report, (*(req)).request_id);
 };
 };
        (*(req_isp)).reapply_type = (((2 as i32)) as u32);
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        __cam_isp_notify_immunesystem_event((((1 as i32)) as u32), (((65537 as i32)) as u32), (*(req)).request_id, ctx);
        if ((*(req_isp)).bubble_report) != 0 {
            __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((1 as i32)) as u32), (*(req)).request_id, ctx_isp);
            atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
        } else {
            (*(req_isp)).bubble_report = (0 as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4186 as i32), ((b"Skip bubble recovery for req %lld ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            if (((*(ctx_isp)).active_req_cnt) <= ((1 as i32))) {
                __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
            }
            atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
        }
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
        { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4201 as i32), ((b"move request %lld to active list(cnt = %d) ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        __cam_isp_ctx_handle_deferred_buf_done_in_bubble(ctx_isp, req);
        if (!((*(req_isp)).bubble_detected)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
            (*(req_isp)).reapply_type = (((2 as i32)) as u32);
            (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
            atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if (!(((*(req_isp)).bubble_report) != 0)) {
            if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                request_id = (*(req)).request_id;
                (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (((1 as i32)) as u32));
                __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
                __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        } else {
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            __cam_isp_ctx_update_event_record(ctx_isp, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_epoch_in_bubble_applied\0".as_ptr()) as *const u8), (4245 as i32), ((b"next Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        cam_req_mgr_debug_delay_detect();
        trace_cam_delay_detect(((b"ISP\0".as_ptr()) as *const u8), ((b"bubble epoch_in_bubble_applied\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).session_hdl, (255 as i32));
    } // label: end
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    if !(req).is_null() {
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((4 as i32)) as u32), (*(req)).request_id);
    }
    return (0 as i32);
    0 as i32
}

// source line 4262
unsafe extern "C" fn __cam_isp_ctx_buf_done_in_bubble_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (((1 as i32)) as u32));
    return rc;
}

// source line 4274
unsafe extern "C" fn __cam_isp_get_notification_evt_params(mut hw_error: u32, mut fence_evt_cause: *mut u32, mut req_mgr_err_code: *mut u32, mut recovery_type: *mut u32) {
    let mut err_type: u32 = 0 as u32;
    let mut err_code: u32 = (0 as u32);
    let mut recovery_type_temp: u32 = 0 as u32;
    err_type = (((51 as i32)) as u32);
    recovery_type_temp = (((3 as i32)) as u32);
    if (((hw_error) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((131072 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((53 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((4 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((60 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((128 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((8 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((59 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((262144 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((54 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((524288 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((55 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((262144 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((65536 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((55 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((1048576 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((56 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((4096 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((256 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((62 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((512 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((16 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((1024 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((64 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((2048 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((128 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((8192 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((512 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((32 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((32768 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((4096 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((65536 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((8192 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((61 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((1048576 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((4194304 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((62 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((5 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if (((hw_error) & ((((2097152 as i32)) as u32)))) != 0 {
        { let __old = err_code; let __nv = (__old | ((((131072 as u64)) as u32))); err_code = __nv; __nv };
        err_type = (((53 as i32)) as u32);
        { let __old = recovery_type_temp; let __nv = (__old | ((((3 as i32)) as u32))); recovery_type_temp = __nv; __nv };
    }
    if ((recovery_type_temp) == ((((7 as i32)) as u32))) {
        recovery_type_temp = (((5 as i32)) as u32);
    }
    if (!((err_code) != 0)) {
        err_code = (0 as u32);
    }
    (*(req_mgr_err_code)) = err_code;
    (*(fence_evt_cause)) = err_type;
    (*(recovery_type)) = recovery_type_temp;
}

// source line 4381
unsafe extern "C" fn __cam_isp_ctx_request_can_reapply(mut req_isp: *mut cam_isp_ctx_req) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
            if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) == (((1 as i32)).wrapping_neg())) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4393
unsafe extern "C" fn __cam_isp_ctx_validate_for_req_reapply_util(mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_end: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        req_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
        ctx = (*(ctx_isp)).base;
        if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        }
        if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_validate_for_req_reapply_util\0".as_ptr()) as *const u8), (4409 as i32), ((b"Active request list empty for ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_validate_for_req_reapply_util\0".as_ptr()) as *const u8), (4414 as i32), ((b"No active/wait req for ctx: %u on link: 0x%x start from pending\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                rc = (0 as i32);
                break '__lbl_end;
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                    if (!(__cam_isp_ctx_request_can_reapply(req_isp))) {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_validate_for_req_reapply_util\0".as_ptr()) as *const u8), (4433 as i32), ((b"Req: %llu in ctx:%u on link: 0x%x fence has partially signaled, cannot do recovery\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((0 as i32)) != 0);
                    { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_validate_for_req_reapply_util\0".as_ptr()) as *const u8), (4448 as i32), ((b"ctx:%u link:0x%x move active req %llu to pending\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id);
 };
}
 };
                }
            }
        }
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((0 as i32)) != 0);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_validate_for_req_reapply_util\0".as_ptr()) as *const u8), (4458 as i32), ((b"ctx:%u link:0x%x move wait req %llu to pending\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id);
 };
}
 };
                }
            }
        }
    } // label: end
    if (!((((((preempt_count()) as u64)) & ((4278190336 as u64)))) != 0)) {
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    }
    return rc;
    0 as i32
}

// source line 4468
unsafe extern "C" fn __cam_isp_ctx_handle_recovery_req_util(mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut req_to_reapply: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_recovery_req_util\0".as_ptr()) as *const u8), (4477 as i32), ((b"No pending request to recover from on ctx: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    req_to_reapply = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    (*(ctx_isp)).substate_activated = (((2 as i32)) as u32);
    (*(ctx_isp)).recovery_req_id = (*(req_to_reapply)).request_id;
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (1 as i32));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_handle_recovery_req_util\0".as_ptr()) as *const u8), (4488 as i32), ((b"Notify CRM to reapply req:%llu for ctx:%u link:0x%x\0".as_ptr()) as *const u8), (*(req_to_reapply)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    rc = __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((7 as i32)) as u32), (*(req_to_reapply)).request_id, ctx_isp);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_recovery_req_util\0".as_ptr()) as *const u8), (4497 as i32), ((b"ctx:%u link:0x%x unable to notify CRM for req %llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).recovery_req_id);
 };
        (*(ctx_isp)).recovery_req_id = (0 as u64);
        atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    }
    return rc;
}

// source line 4505
unsafe extern "C" fn __cam_isp_ctx_trigger_error_req_reapply(mut err_event_data: *mut cam_isp_hw_error_event_data, mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut err_type: u32 = 0 as u32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_end: {
        rc = (0 as i32);
        err_type = (*(err_event_data)).error_type;
        ctx = (*(ctx_isp)).base;
        if (((((err_type) & ((((128 as i32)) as u32)))) != 0) && (((((((isp_ctx_debug).disable_internal_recovery_mask) as u64)) & ((2 as u64)))) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_trigger_error_req_reapply\0".as_ptr()) as *const u8), (4517 as i32), ((b"Internal recovery for bus overflow is disabled, err_type: 0x%x\0".as_ptr()) as *const u8), err_type);
 };
}
 };
            (*(err_event_data)).try_internal_recovery = ((0 as i32)) != 0;
            return ((22 as i32)).wrapping_neg();
        }
        if (((((err_type) & ((((86016 as i32)) as u32)))) != 0) && (((((((isp_ctx_debug).disable_internal_recovery_mask) as u64)) & ((8 as u64)))) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_trigger_error_req_reapply\0".as_ptr()) as *const u8), (4527 as i32), ((b"Internal recovery for CSID recoverable error is disabled, err_type: 0x%x\0".as_ptr()) as *const u8), err_type);
 };
}
 };
            (*(err_event_data)).try_internal_recovery = ((0 as i32)) != 0;
            return ((22 as i32)).wrapping_neg();
        }
        rc = __cam_isp_ctx_validate_for_req_reapply_util(ctx_isp);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = __cam_isp_ctx_handle_recovery_req_util(ctx_isp);
        if (rc) != 0 {
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_trigger_error_req_reapply\0".as_ptr()) as *const u8), (4547 as i32), ((b"Triggered internal recovery for req:%llu ctx:%u on link 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).recovery_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 4553
unsafe extern "C" fn __cam_isp_ctx_handle_error(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut error: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut found: bool = false;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_to_report: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_to_dump: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_isp_to_report: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut error_request_id: u64 = 0 as u64;
    let mut fence_map_out: *mut cam_hw_fence_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
    let mut recovery_type: u32 = 0 as u32;
    let mut fence_evt_cause: u32 = 0 as u32;
    let mut req_mgr_err_code: u32 = 0 as u32;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut error_event_data: *mut cam_isp_hw_error_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_error_event_data);
    '__lbl_exit: {
        '__lbl_end: {
            '__lbl_move_to_pending: {
                rc = (0 as i32);
                i = (0 as u32);
                found = ((0 as i32)) != 0;
                req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
                req_to_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
                req_to_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
                req_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
                req_isp_to_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
                fence_map_out = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
                ctx = (*(ctx_isp)).base;
                error_event_data = ((evt_data) as *mut cam_isp_hw_error_event_data);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4576 as i32), ((b"Enter HW error_type = %d, ctx:%u on link 0x%x\0".as_ptr()) as *const u8), (*(error_event_data)).error_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (*(error_event_data)).try_internal_recovery {
                    rc = __cam_isp_ctx_trigger_error_req_reapply(error_event_data, ctx_isp);
                    if (!((rc) != 0)) {
                        break '__lbl_exit;
                    }
                }
                if (!((*(ctx_isp)).offline_context)) {
                    __cam_isp_ctx_pause_crm_timer(ctx);
                }
                __cam_isp_ctx_dump_frame_timing_record(ctx_isp);
                __cam_isp_ctx_print_event_record(ctx_isp);
                __cam_isp_ctx_trigger_reg_dump((((3 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
                __cam_isp_get_notification_evt_params((*(error_event_data)).error_type, (((&raw mut (fence_evt_cause))) as *mut u32), (((&raw mut (req_mgr_err_code))) as *mut u32), (((&raw mut (recovery_type))) as *mut u32));
                if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4601 as i32), ((b"handling error with no active request, ctx:%u on link 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4605 as i32), ((b"Error with no active/wait request, ctx:%u on link 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
                        break '__lbl_end;
                    } else {
                        req_to_dump = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                    }
                } else {
                    req_to_dump = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                }
                req_isp = (((*(req_to_dump)).req_priv) as *mut cam_isp_ctx_req);
                if (*(error_event_data)).enable_req_dump {
                    rc = cam_isp_ctx_dump_req(req_isp, (0 as u64), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), ((0 as i32)) != 0);
                }
                __cam_isp_ctx_update_state_monitor_array(ctx_isp, (0 as u32), (*(req_to_dump)).request_id);
                {
                    { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                        if (!(((*(req_isp)).bubble_report) != 0)) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4630 as i32), ((b"signalled error for req %llu, ctx:%u on link 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            {
                                i = (0 as u32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_2; }
                                    fence_map_out = (((((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))) as *mut cam_hw_fence_map_entry);
                                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4638 as i32), ((b"req %llu, Sync fd 0x%x ctx %u, link 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                        rc = cam_sync_signal((*(fence_map_out)).sync_id, (((3 as i32)) as u32), fence_evt_cause);
                                        (*(fence_map_out)).sync_id = ((1 as i32)).wrapping_neg();
                                    }
                                    if (((*(fence_map_out)).early_sync_id) > ((0 as i32))) {
                                        rc = cam_sync_signal((*(fence_map_out)).early_sync_id, (((3 as i32)) as u32), fence_evt_cause);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4656 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(fence_map_out)).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                        }
                                        (*(fence_map_out)).early_sync_id = ((1 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                            __cam_isp_ctx_move_req_to_free_list(ctx, req);
                            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        } else {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                if found {
                    break '__lbl_move_to_pending;
                }
                {
                    { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                        if (!(((*(req_isp)).bubble_report) != 0)) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4681 as i32), ((b"signalled error for req %llu, ctx %u, link 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            {
                                i = (0 as u32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_4; }
                                    fence_map_out = (((((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))) as *mut cam_hw_fence_map_entry);
                                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4689 as i32), ((b"req %llu, Sync fd 0x%x ctx %u link 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                        rc = cam_sync_signal((*(fence_map_out)).sync_id, (((3 as i32)) as u32), fence_evt_cause);
                                        (*(fence_map_out)).sync_id = ((1 as i32)).wrapping_neg();
                                    }
                                    if (((*(fence_map_out)).early_sync_id) > ((0 as i32))) {
                                        rc = cam_sync_signal((*(fence_map_out)).early_sync_id, (((3 as i32)) as u32), fence_evt_cause);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4706 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), (*(fence_map_out)).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                        }
                                        (*(fence_map_out)).early_sync_id = ((1 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                            __cam_isp_ctx_move_req_to_free_list(ctx, req);
                        } else {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_3;
                        }
                    }
                }
            } // label: move_to_pending
            if found {
                {
                    { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                        list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                        { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    }
                }
                {
                    { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
                        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                        list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                    }
                }
            }
        } // label: end
        '__kf_loop_7: loop {
            '__kf_dw_7: {
                if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                    error_request_id = (((*(ctx_isp)).last_applied_req_id) as u64);
                    break '__kf_loop_7;
                }
                req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                error_request_id = (((*(ctx_isp)).last_applied_req_id) as u64);
                if ((*(req_isp)).bubble_report) != 0 {
                    req_to_report = req;
                    req_isp_to_report = (((*(req_to_report)).req_priv) as *mut cam_isp_ctx_req);
                    break '__kf_loop_7;
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_8; }
                        if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((3 as i32)) as u32), fence_evt_cause);
                            ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                        }
                        if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                            rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((3 as i32)) as u32), fence_evt_cause);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4782 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            }
                            ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                __cam_isp_ctx_move_req_to_free_list(ctx, req);
            }
            if !((((*(req)).request_id) < ((((*(ctx_isp)).last_applied_req_id) as u64)))) { break '__kf_loop_7; }
        }
        if (*(ctx_isp)).offline_context {
            break '__lbl_exit;
        }
        error = (((2 as i32)) as u32);
        if ((!(req_isp_to_report).is_null()) && (((*(req_isp_to_report)).bubble_report) != 0)) {
            if (*(error_event_data)).recovery_enabled {
                error = (((1 as i32)) as u32);
            }
        }
        __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), error, error_request_id, ctx_isp);
        if ((error) == ((((2 as i32)) as u32))) {
            __cam_isp_ctx_notify_v4l2_error_event(recovery_type, req_mgr_err_code, error_request_id, ctx);
        }
        (*(ctx_isp)).substate_activated = (((5 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_error\0".as_ptr()) as *const u8), (4814 as i32), ((b"Handling error done on ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: exit
    return rc;
    0 as i32
}

// source line 4820
unsafe extern "C" fn __cam_isp_ctx_fs2_sof_in_sof_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_sof_event_data);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut request_id: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
        ctx = (*(ctx_isp)).base;
        request_id = (0 as u64);
        if (!(!(evt_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_fs2_sof_in_sof_state\0".as_ptr()) as *const u8), (4831 as i32), ((b"in valid sof event data, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_fs2_sof_in_sof_state\0".as_ptr()) as *const u8), (4838 as i32), ((b"frame id: %lld time stamp:0x%llx, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            break '__lbl_end;
        }
        if (((*(ctx_isp)).active_req_cnt) <= ((2 as i32))) {
            __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
            {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                        request_id = (*(req)).request_id;
                        (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                        break '__kf_loop_1;
                    }
                }
            }
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        }
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((3 as i32)) as u32), request_id);
    } // label: end
    return rc;
    0 as i32
}

// source line 4864
unsafe extern "C" fn __cam_isp_ctx_fs2_buf_done(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut done: *mut cam_isp_hw_done_event_data = ((evt_data) as *mut cam_isp_hw_done_event_data);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut prev_active_req_cnt: i32 = (0 as i32);
    let mut curr_req_id: i32 = (0 as i32);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    prev_active_req_cnt = (*(ctx_isp)).active_req_cnt;
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    if !(req).is_null() {
        curr_req_id = (((*(req)).request_id) as i32);
    }
    rc = __cam_isp_ctx_handle_buf_done_in_activated_state(ctx_isp, done, (0 as u32));
    if ((prev_active_req_cnt) == ((((*(ctx_isp)).active_req_cnt).wrapping_add((1 as i32))))) {
        if (((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0) && ((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_fs2_buf_done\0".as_ptr()) as *const u8), (4887 as i32), ((b"No request, move to SOF, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            (*(ctx_isp)).substate_activated = (0 as u32);
            if (((*(ctx_isp)).reported_req_id) < (((curr_req_id) as i64))) {
                (*(ctx_isp)).reported_req_id = ((curr_req_id) as i64);
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, ((curr_req_id) as u64), (0 as u32));
            }
        }
    }
    return rc;
}

// source line 4902
unsafe extern "C" fn __cam_isp_ctx_fs2_buf_done_in_epoch(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __cam_isp_ctx_fs2_buf_done(ctx_isp, evt_data);
    return rc;
}

// source line 4911
unsafe extern "C" fn __cam_isp_ctx_fs2_buf_done_in_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __cam_isp_ctx_fs2_buf_done(ctx_isp, evt_data);
    return rc;
}

// source line 4921
unsafe extern "C" fn __cam_isp_ctx_fs2_reg_upd_in_sof(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    '__lbl_end: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        ctx = (*(ctx_isp)).base;
        if (((((*(ctx)).state) != ((((5 as i32)) as u32)))) && ((((*(ctx_isp)).frame_id) > ((((1 as i32)) as u64))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_fs2_reg_upd_in_sof\0".as_ptr()) as *const u8), (4930 as i32), ((b"invalid RUP\0".as_ptr()) as *const u8));
 };
}
 };
            break '__lbl_end;
        }
        if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (((*(req_isp)).num_fence_map_out) == ((*(req_isp)).num_acked)) {
                __cam_isp_ctx_move_req_to_free_list(ctx, req);
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_fs2_reg_upd_in_sof\0".as_ptr()) as *const u8), (4949 as i32), ((b"receive rup in unexpected state, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
        }
        if ((req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request))) {
            __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((2 as i32)) as u32), (*(req)).request_id);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4960
unsafe extern "C" fn __cam_isp_ctx_fs2_reg_upd_in_applied_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut request_id: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        ctx = (*(ctx_isp)).base;
        request_id = (0 as u64);
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_fs2_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (4971 as i32), ((b"Reg upd ack with no waiting request, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        if (((*(req_isp)).num_fence_map_out) != ((0 as u32))) {
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_fs2_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (4983 as i32), ((b"move request %lld to active list(cnt = %d), ctx:%u,link:0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        } else {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
        }
        (*(ctx_isp)).substate_activated = (((2 as i32)) as u32);
        if (((*(req_isp)).num_fence_map_out) != ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        if (((*(ctx_isp)).active_req_cnt) <= ((2 as i32))) {
            {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                        request_id = (*(req)).request_id;
                        (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                        break '__kf_loop_1;
                    }
                }
            }
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_fs2_reg_upd_in_applied_state\0".as_ptr()) as *const u8), (5015 as i32), ((b"next Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    if ((((req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request)))) && ((!((rc) != 0)))) {
        __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((2 as i32)) as u32), (*(req)).request_id);
    }
    return rc;
    0 as i32
}

// source line 5026
unsafe extern "C" fn __cam_isp_ctx_notify_aeb_error_for_sec_event(mut ctx_isp: *mut cam_isp_context) {
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    if (({ let __lp = ((&raw mut (*(ctx_isp)).aeb_error_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) <= ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_notify_aeb_error_for_sec_event\0".as_ptr()) as *const u8), (5034 as i32), ((b"AEB slave RDI's current request's SOF seen after next req is applied for ctx: %u on link: 0x%x last_applied_req: %llu err_cnt: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).aeb_error_cnt);
 };
        return;
    }
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_notify_aeb_error_for_sec_event\0".as_ptr()) as *const u8), (5040 as i32), ((b"Fatal - AEB slave RDI's current request's SOF seen after next req is applied, EPOCH height need to be re-configured for ctx: %u on link: 0x%x err_cnt: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).aeb_error_cnt);
 };
    if (!((*(ctx_isp)).offline_context)) {
        __cam_isp_ctx_pause_crm_timer(ctx);
    }
    __cam_isp_ctx_trigger_reg_dump((((3 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
    __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((2 as i32)) as u32), (((*(ctx_isp)).last_applied_req_id) as u64), ctx_isp);
    __cam_isp_ctx_notify_v4l2_error_event((((3 as i32)) as u32), (((256 as u64)) as u32), (((*(ctx_isp)).last_applied_req_id) as u64), ctx);
    (*(ctx_isp)).substate_activated = (((6 as i32)) as u32);
    __cam_isp_ctx_dump_frame_timing_record(ctx_isp);
}

// source line 5064
unsafe extern "C" fn __cam_isp_ctx_trigger_internal_recovery(mut sync_frame_drop: bool, mut ctx_isp: *mut cam_isp_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut do_recovery: bool = false;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    '__lbl_end: {
        rc = (0 as i32);
        do_recovery = ((1 as i32)) != 0;
        ctx = (*(ctx_isp)).base;
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        req_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            if (((((sync_frame_drop) as i32)) != 0) && ((!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)))) {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            } else {
                do_recovery = ((0 as i32)) != 0;
            }
        }
        if (!(do_recovery)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_trigger_internal_recovery\0".as_ptr()) as *const u8), (5092 as i32), ((b"No request to perform recovery - ctx: %u on link: 0x%x last_applied: %lld last_buf_done: %lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).last_applied_req_id, ((*(ctx_isp)).req_info).last_bufdone_req_id);
 };
            break '__lbl_end;
        }
        if (!(!(req).is_null())) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            if (((*(req)).request_id) != ((((*(ctx_isp)).last_applied_req_id) as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_trigger_internal_recovery\0".as_ptr()) as *const u8), (5102 as i32), ((b"Top of wait list req: %llu does not match with last applied: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).last_applied_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
        }
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (1 as i32));
        atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
        (*(ctx_isp)).recovery_req_id = (*(req)).request_id;
        if ((*(ctx_isp)).active_req_cnt) != 0 {
            (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_trigger_internal_recovery\0".as_ptr()) as *const u8), (5120 as i32), ((b"Active req cnt: %u wait for all buf dones before kicking in recovery on req: %lld ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).active_req_cnt, (*(ctx_isp)).recovery_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        } else {
            rc = __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((7 as i32)) as u32), (*(ctx_isp)).recovery_req_id, ctx_isp);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_trigger_internal_recovery\0".as_ptr()) as *const u8), (5128 as i32), ((b"Unable to perform internal recovery [bubble reporting failed] for req: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).recovery_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                __cam_isp_context_reset_internal_recovery_params(ctx_isp);
                break '__lbl_end;
            }
            (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 5142
unsafe extern "C" fn __cam_isp_ctx_handle_secondary_events(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut recover: bool = false;
    let mut sync_frame_drop: bool = false;
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut sec_evt_data: *mut cam_isp_hw_secondary_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_secondary_event_data);
    '__lbl_end: {
        rc = (0 as i32);
        recover = ((0 as i32)) != 0;
        sync_frame_drop = ((0 as i32)) != 0;
        ctx = (*(ctx_isp)).base;
        sec_evt_data = ((evt_data) as *mut cam_isp_hw_secondary_event_data);
        if (!((*(ctx_isp)).aeb_enabled)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5155 as i32), ((b"Recovery not supported for non-AEB ctx: %u on link: 0x%x reject sec evt: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(sec_evt_data)).evt_type);
 };
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5162 as i32), ((b"Internal recovery in progress in ctx: %u on link: 0x%x reject sec evt: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(sec_evt_data)).evt_type);
 };
            break '__lbl_end;
        }
        match (((*(sec_evt_data)).evt_type) as i128) {
            0 => '__kf_sw_1: {
                __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((8 as i32)) as u32), (((*(ctx_isp)).last_applied_req_id) as u64));
                __cam_isp_ctx_update_frame_timing_record((((6 as i32)) as u32), ctx_isp);
                if (((((*(ctx_isp)).substate_activated) == ((((1 as i32)) as u32)))) || ((((*(ctx_isp)).substate_activated) == ((((4 as i32)) as u32))))) {
                    __cam_isp_ctx_notify_aeb_error_for_sec_event(ctx_isp);
                } else {
                    (*(ctx_isp)).aeb_error_cnt = (0 as u32);
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((9 as i32)) as u32), (((*(ctx_isp)).last_applied_req_id) as u64));
                (*(ctx_isp)).out_of_sync_cnt = (0 as u32);
                if (((((*(ctx_isp)).substate_activated) == ((((1 as i32)) as u32)))) || ((((*(ctx_isp)).substate_activated) == ((((4 as i32)) as u32))))) {
                    recover = ((1 as i32)) != 0;
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5210 as i32), ((b"Programming delay input frame dropped ctx: %u on link: 0x%x last_applied_req: %llu, kicking in internal recovery....\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).last_applied_req_id);
 };
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((10 as i32)) as u32), (((*(ctx_isp)).last_applied_req_id) as u64));
                if (!(((*(ctx_isp)).frame_id) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5223 as i32), ((b"Sensor sync [vc mismatch] frame dropped at stream on ctx: %u link: 0x%x frame_id: %u last_applied_req: %lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).frame_id, (*(ctx_isp)).last_applied_req_id);
 };
                    rc = ((1 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((!(({ let __lp = ((&raw mut (*(ctx_isp)).out_of_sync_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0))) && ((((*(ctx_isp)).recovery_req_id) == ((((*(ctx_isp)).last_applied_req_id) as u64))))) {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5233 as i32), ((b"Sensor sync [vc mismatch] frame dropped ctx: %u on link: 0x%x last_applied_req: %llu last_recovered_req: %llu out_of_sync_cnt: %u, recovery maybe in progress...\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).recovery_req_id, (*(ctx_isp)).out_of_sync_cnt);
 };
                    break '__kf_sw_1;
                }
                recover = ((1 as i32)) != 0;
                sync_frame_drop = ((1 as i32)) != 0;
                (*(ctx_isp)).out_of_sync_cnt = (0 as u32);
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_handle_secondary_events\0".as_ptr()) as *const u8), (5243 as i32), ((b"Sensor sync [vc mismatch] frame dropped ctx: %u on link: 0x%x last_applied_req: %llu last_recovered_req: %llu out_of_sync_cnt: %u, kicking in internal recovery....\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).recovery_req_id, (*(ctx_isp)).out_of_sync_cnt);
 };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if (((((recover) as i32)) != 0) && ((!(((((((isp_ctx_debug).disable_internal_recovery_mask) as u64)) & ((1 as u64)))) != 0)))) {
            rc = __cam_isp_ctx_trigger_internal_recovery(sync_frame_drop, ctx_isp);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 5465
#[inline(always)]
unsafe extern "C" fn cam_isp_context_apply_evt_injection(mut ctx: *mut cam_context) -> i32 {
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut evt_inject_params: *mut cam_hw_inject_evt_param = (((&raw mut (*(ctx_isp)).evt_inject_params)) as *mut cam_hw_inject_evt_param);
    let mut inject_evt: cam_common_evt_inject_data = { let mut __init: cam_common_evt_inject_data = core::mem::zeroed();
__init.buf_done_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut rc: i32 = 0 as i32;
    (inject_evt).evt_params = evt_inject_params;
    rc = cam_context_apply_evt_injection(ctx, (((((&raw mut (inject_evt))) as *mut cam_common_evt_inject_data)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_apply_evt_injection\0".as_ptr()) as *const u8), (5476 as i32), ((b"Fail to apply event injection ctx_id: %u link: 0x%x req_id: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(evt_inject_params)).req_id);
 };
    }
    (*(evt_inject_params)).is_valid = ((0 as i32)) != 0;
    return rc;
}

// source line 5483
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_update_fcg_prediction_idx(mut ctx: *mut cam_context, mut request_id: u64, mut fcg_tracker: *mut cam_isp_fcg_prediction_tracker, mut fcg_info: *mut cam_isp_fcg_config_info) {
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut fcg_caps: *mut cam_isp_fcg_caps = (*(fcg_tracker)).fcg_caps;
    let mut max_fcg_predictions: u32 = (*(fcg_caps)).max_ife_fcg_predictions;
    if (((((*(fcg_tracker)).sum_skipped) == ((0 as u32)))) || ((((*(fcg_tracker)).sum_skipped) > (max_fcg_predictions)))) {
        (*(fcg_info)).use_current_cfg = ((1 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_update_fcg_prediction_idx\0".as_ptr()) as *const u8), (5501 as i32), ((b"Apply req: %llu, Use current FCG value, frame_id: %llu, ctx_id: %u\0".as_ptr()) as *const u8), request_id, (*(ctx_isp)).frame_id, (*(ctx)).ctx_id);
 };
}
 };
    } else {
        (*(fcg_info)).prediction_idx = (*(fcg_tracker)).sum_skipped;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_update_fcg_prediction_idx\0".as_ptr()) as *const u8), (5507 as i32), ((b"Apply req: %llu, FCG prediction: %u, frame_id: %llu, ctx_id: %u\0".as_ptr()) as *const u8), request_id, (*(fcg_tracker)).sum_skipped, (*(ctx_isp)).frame_id, (*(ctx)).ctx_id);
 };
}
 };
    }
}

// source line 5511
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_print_fcg_tracker(mut fcg_tracker: *mut cam_isp_fcg_prediction_tracker) {
    let mut skipped_list: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut skip_info: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    let mut i: i32 = (0 as i32);
    {
        skip_info = { {
}
((((((((*((((&raw mut (*(fcg_tracker)).skipped_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(skip_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; skip_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(skip_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(fcg_tracker)).skipped_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*((((&raw mut (skipped_list))) as *mut u32)).wrapping_offset((i) as isize)) = (*(skip_info)).num_frame_skipped;
            { let __old = i; let __nv = __old.wrapping_add((1 as i32)); i = __nv; __nv };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_print_fcg_tracker\0".as_ptr()) as *const u8), (5527 as i32), ((b"FCG tracker num_skipped: %u, sum_skipped: %u, skipped list: [%u, %u, %u]\0".as_ptr()) as *const u8), (*(fcg_tracker)).num_skipped, (*(fcg_tracker)).sum_skipped, (*((((&raw mut (skipped_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (skipped_list))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (skipped_list))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
}

// source line 5530
unsafe extern "C" fn __cam_isp_ctx_apply_req_in_activated_state(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request, mut next_state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut active_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut active_req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut cfg: cam_hw_config_args = core::mem::zeroed::<cam_hw_config_args>();
    let mut skip_info: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    let mut fcg_tracker: *mut cam_isp_fcg_prediction_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_prediction_tracker);
    let mut fcg_info: *mut cam_isp_fcg_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_info);
    '__lbl_end: {
        rc = (0 as i32);
        active_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        ctx_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
        cfg = { let mut __init: cam_hw_config_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        atomic_set((((&raw mut (*(ctx_isp)).mswitch_default_apply_delay_ref_cnt)) as *mut atomic_t), (*(ctx_isp)).mswitch_default_apply_delay_max_cnt);
        if (*(apply)).re_apply {
            if (((*(apply)).request_id) <= ((((*(ctx_isp)).last_applied_req_id) as u64))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5556 as i32), ((b"ctx_id:%u link: 0x%x Trying to reapply the same request %llu again\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id);
 };
 };
                return (0 as i32);
            }
        }
        if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5564 as i32), ((b"ctx_id:%u link: 0x%x No available request for Apply id %lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id);
 };
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5579 as i32), ((b"ctx_id:%u link: 0x%x Processing bubble cannot apply Request Id %llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id);
 };
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5592 as i32), ((b"ctx_id:%u link: 0x%x Processing recovery cannot apply Request Id %lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id);
 };
 };
            rc = ((11 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            active_req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        }
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if (((*(req)).request_id) != ((*(apply)).request_id)) {
            { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5614 as i32), ((b"ctx_id:%u link: 0x%x Invalid Request Id asking %llu existing %llu\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id, (*(req)).request_id);
 };
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5622 as i32), ((b"Apply request %lld in Substate[%s] ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        if !(active_req).is_null() {
            active_req_isp = (((*(active_req)).req_priv) as *mut cam_isp_ctx_req);
        }
        if (((*(ctx_isp)).active_req_cnt) >= ((2 as i32))) {
            { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5633 as i32), ((b"Reject apply request (id %lld) due to congestion(cnt = %d) ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
            if !(active_req).is_null() {
                __cam_isp_ctx_handle_buf_done_fail_log(ctx_isp, (*(active_req)).request_id, active_req_isp);
            }
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if !(active_req).is_null() {
            __cam_isp_ctx_trigger_reg_dump((((4 as i32)) as u32), ctx, (((&raw mut (*(active_req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data));
            (*(active_req_isp)).is_reg_dump_triggered = ((1 as i32)) != 0;
        }
        (*(ctx_isp)).congestion_cnt = (0 as u32);
        (*(req_isp)).bubble_report = (*(apply)).report_if_bubble;
        (*(req_isp)).num_acked = (0 as u32);
        (*(req_isp)).num_deferred_acks = (0 as u32);
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
        (cfg).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (cfg).request_id = (*(req)).request_id;
        (cfg).hw_update_entries = (*(req_isp)).cfg;
        (cfg).num_hw_update_entries = (*(req_isp)).num_cfg;
        (cfg).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
        (cfg).init_packet = ((0 as i32)) != 0;
        (cfg).reapply_type = (*(req_isp)).reapply_type;
        (cfg).cdm_reset_before_apply = (*(req_isp)).cdm_reset_before_apply;
        ((*(req_isp)).hw_update_data).force_disable_drv = (*(apply)).frame_duration_changing;
        if (((((((*(ctx_isp)).evt_inject_params).is_valid) as i32)) != 0) && ((((*(req)).request_id) == (((*(ctx_isp)).evt_inject_params).req_id)))) {
            rc = cam_isp_context_apply_evt_injection((*(ctx_isp)).base);
            if (!((rc) != 0)) {
                break '__lbl_end;
            }
        }
        fcg_tracker = (((&raw mut (*(ctx_isp)).fcg_tracker)) as *mut cam_isp_fcg_prediction_tracker);
        fcg_info = (((&raw mut ((*(req_isp)).hw_update_data).fcg_info)) as *mut cam_isp_fcg_config_info);
        if (!((list_empty((((((&raw mut (*(fcg_tracker)).skipped_list)) as *mut list_head)) as *const list_head))) != 0)) {
            __cam_isp_ctx_print_fcg_tracker(fcg_tracker);
            skip_info = { {
}
((((((((*((((&raw mut (*(fcg_tracker)).skipped_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) };
            { let __lp = ((&raw mut (*(fcg_tracker)).sum_skipped)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(skip_info)).num_frame_skipped); *__lp = __nv; __nv };
            if core::hint::unlikely((((((!((0 as u32)))).wrapping_sub((*(fcg_tracker)).sum_skipped))) < ((*(fcg_tracker)).num_skipped))) {
                (*(fcg_tracker)).num_skipped = (((!((0 as u32)))).wrapping_sub((*(fcg_tracker)).sum_skipped));
            }
            { let __lp = ((&raw mut (*(fcg_tracker)).sum_skipped)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(fcg_tracker)).num_skipped); *__lp = __nv; __nv };
            (*(skip_info)).num_frame_skipped = (*(fcg_tracker)).num_skipped;
            (*(fcg_tracker)).num_skipped = (0 as u32);
            list_rotate_left((((&raw mut (*(fcg_tracker)).skipped_list)) as *mut list_head));
            __cam_isp_ctx_print_fcg_tracker(fcg_tracker);
            __cam_isp_ctx_update_fcg_prediction_idx(ctx, (*(apply)).request_id, fcg_tracker, fcg_info);
        }
        atomic_set((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t), (1 as i32));
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_config).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_config_args)) as *mut core::ffi::c_void));
        if (!((rc) != 0)) {
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            atomic_set((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t), (0 as i32));
            (*(ctx_isp)).substate_activated = next_state;
            (*(ctx_isp)).last_applied_req_id = (((*(apply)).request_id) as i64);
            (*(ctx_isp)).last_applied_jiffies = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            if (atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((0 as i32)) != 0);
            } else {
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5721 as i32), ((b"new Substate[%s], applied req %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type(next_state), (*(ctx_isp)).last_applied_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            if ((((*(apply)).last_applied_done_timestamp) != 0) && ((((((*(ctx_isp)).boot_timestamp).wrapping_sub((((100000 as i32)) as u64)))) < ((*(apply)).last_applied_done_timestamp)))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5729 as i32), ((b"Apply delayed req:%llu, link:0x%x, timestamp sof:0x%llx applied:0x%llx\0".as_ptr()) as *const u8), (*(apply)).request_id, (*(ctx)).link_hdl, (*(ctx_isp)).boot_timestamp, (*(apply)).last_applied_done_timestamp);
 };
                __cam_isp_ctx_notify_v4l2_error_event((((1 as i32)) as u32), (((2097152 as u64)) as u32), (*(apply)).request_id, ctx);
            }
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((1 as i32)) as u32), (*(req)).request_id);
            __cam_isp_ctx_update_event_record(ctx_isp, (((1 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } else {
            if ((rc) == (((114 as i32)).wrapping_neg())) {
                spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
                (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
                atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
                list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
                { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5752 as i32), ((b"move request %lld to active list(cnt = %d), ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            } else {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_req_in_activated_state\0".as_ptr()) as *const u8), (5756 as i32), ((b"ctx_id:%u link: 0x%x,Can not apply (req %lld) the configuration, rc %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(apply)).request_id, rc);
 };
 };
            }
        }
        atomic_set((((&raw mut (*(ctx_isp)).apply_in_progress)) as *mut atomic_t), (0 as i32));
    } // label: end
    return rc;
    0 as i32
}

// source line 5764
unsafe extern "C" fn __cam_isp_ctx_apply_req_in_sof(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_sof\0".as_ptr()) as *const u8), (5773 as i32), ((b"current Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    rc = __cam_isp_ctx_apply_req_in_activated_state(ctx, apply, (((1 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_sof\0".as_ptr()) as *const u8), (5778 as i32), ((b"new Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_sof\0".as_ptr()) as *const u8), (5783 as i32), ((b"Apply failed in Substate[%s], rc %d, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    return rc;
}

// source line 5788
unsafe extern "C" fn __cam_isp_ctx_apply_req_in_epoch(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_epoch\0".as_ptr()) as *const u8), (5797 as i32), ((b"current Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    rc = __cam_isp_ctx_apply_req_in_activated_state(ctx, apply, (((1 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_epoch\0".as_ptr()) as *const u8), (5802 as i32), ((b"new Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_epoch\0".as_ptr()) as *const u8), (5807 as i32), ((b"Apply failed in Substate[%s], rc %d, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    return rc;
}

// source line 5812
unsafe extern "C" fn __cam_isp_ctx_apply_req_in_bubble(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_bubble\0".as_ptr()) as *const u8), (5821 as i32), ((b"current Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    rc = __cam_isp_ctx_apply_req_in_activated_state(ctx, apply, (((4 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_bubble\0".as_ptr()) as *const u8), (5826 as i32), ((b"new Substate[%s], ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req_in_bubble\0".as_ptr()) as *const u8), (5831 as i32), ((b"Apply failed in Substate[%s], rc %d, ctx %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    return rc;
}

// source line 5836
unsafe extern "C" fn __cam_isp_ctx_find_mup_for_default_settings(mut req_id: i64, mut ctx: *mut cam_context, mut switch_req: *mut *mut cam_ctx_request) {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut temp_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_find_mup_for_default_settings\0".as_ptr()) as *const u8), (5845 as i32), ((b"Pending list empty, unable to find mup for req: %lld ctx: %u\0".as_ptr()) as *const u8), req_id, (*(ctx)).ctx_id);
 };
}
 };
        return;
    }
    {
        { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = temp_req; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(temp_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(req)).request_id) == (((req_id) as u64))) {
                let mut req_isp: *mut cam_isp_ctx_req = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                if ((*(req_isp)).hw_update_data).mup_en {
                    (*(switch_req)) = req;
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_find_mup_for_default_settings\0".as_ptr()) as *const u8), (5858 as i32), ((b"Found mup for last applied max pd req: %lld in ctx: %u\0".as_ptr()) as *const u8), req_id, (*(ctx)).ctx_id);
 };
}
 };
                }
            }
        }
    }
}

// source line 5864
unsafe extern "C" fn __cam_isp_ctx_apply_default_req_settings(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut skip_rup_aup: bool = false;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut isp_ctx: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut cfg: cam_hw_config_args = core::mem::zeroed::<cam_hw_config_args>();
    '__lbl_end: {
        rc = (0 as i32);
        skip_rup_aup = ((0 as i32)) != 0;
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        req_isp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
        isp_ctx = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        cfg = { let mut __init: cam_hw_config_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        if ((((((*(isp_ctx)).mode_switch_en) as i32)) != 0) && (((((*(isp_ctx)).handle_mswitch) as i32)) != 0)) {
            if (((((*(apply)).last_applied_max_pd_req) > ((0 as i64)))) && ((((atomic_dec_and_test((((&raw mut (*(isp_ctx)).mswitch_default_apply_delay_ref_cnt)) as *mut atomic_t))) as i32)) != 0)) {
                __cam_isp_ctx_find_mup_for_default_settings((*(apply)).last_applied_max_pd_req, ctx, (((&raw mut (req))) as *mut *mut cam_ctx_request));
            }
            if !(req).is_null() {
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_default_req_settings\0".as_ptr()) as *const u8), (5889 as i32), ((b"Applying IQ for mode switch req: %lld ctx: %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id);
 };
}
 };
                (cfg).ctxt_to_hw_map = (*(isp_ctx)).hw_ctx;
                (cfg).request_id = (*(req)).request_id;
                (cfg).hw_update_entries = (*(req_isp)).cfg;
                (cfg).num_hw_update_entries = (*(req_isp)).num_cfg;
                (cfg).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
                (cfg).init_packet = ((0 as i32)) != 0;
                (cfg).reapply_type = (((1 as i32)) as u32);
                (cfg).cdm_reset_before_apply = (*(req_isp)).cdm_reset_before_apply;
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_config).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_config_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_default_req_settings\0".as_ptr()) as *const u8), (5903 as i32), ((b"Failed to apply req: %lld IQ settings in ctx: %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id);
 };
                    break '__lbl_end;
                }
                skip_rup_aup = ((1 as i32)) != 0;
                (*(req_isp)).reapply_type = (((2 as i32)) as u32);
            }
        }
        if (*(isp_ctx)).use_default_apply {
            (hw_cmd_args).ctxt_to_hw_map = (*(isp_ctx)).hw_ctx;
            (hw_cmd_args).cmd_type = (0 as u32);
            (((isp_hw_cmd_args).u).default_cfg_params).last_applied_max_pd_req = (*(apply)).last_applied_max_pd_req;
            (((isp_hw_cmd_args).u).default_cfg_params).force_disable_drv = (*(apply)).frame_duration_changing;
            (isp_hw_cmd_args).cmd_type = (((7 as i32)) as u32);
            (isp_hw_cmd_args).cmd_data = (((((&raw mut (skip_rup_aup))) as *mut bool)) as *mut core::ffi::c_void);
            ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_apply_default_req_settings\0".as_ptr()) as *const u8), (5931 as i32), ((b"Failed to apply default settings rc %d ctx %u, link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_default_req_settings\0".as_ptr()) as *const u8), (5934 as i32), ((b"Applied default settings rc %d ctx: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 5941
unsafe extern "C" fn __cam_isp_ctx_handle_reg_dump(mut ctx: *mut cam_context) {
    let mut active_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut active_req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        active_req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    }
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    if !(active_req).is_null() {
        active_req_isp = (((*(active_req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_reg_dump\0".as_ptr()) as *const u8), (5955 as i32), ((b"Handling reg dump for active req %llu, ctx %d\0".as_ptr()) as *const u8), (*(active_req)).request_id, (*(ctx)).ctx_id);
 };
}
 };
        if (!((*(active_req_isp)).is_reg_dump_triggered)) {
            __cam_isp_ctx_trigger_reg_dump((((4 as i32)) as u32), ctx, (((&raw mut (*(active_req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data));
            (*(active_req_isp)).is_reg_dump_triggered = ((1 as i32)) != 0;
        }
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_reg_dump\0".as_ptr()) as *const u8), (5963 as i32), ((b"No active req, hence not doing reg_dump for ctx id %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id);
 };
}
 };
    }
}

// source line 5967
unsafe extern "C" fn cam_isp_ctx_user_dump_req_list(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut head: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    head = ((dump_struct) as *mut list_head);
    addr = ((addr_ptr) as *mut u64);
    if (!((list_empty(((head) as *const list_head))) != 0)) {
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(req)).request_id;
            }
        }
    }
    return ((addr) as *mut core::ffi::c_void);
}

// source line 5987
unsafe extern "C" fn cam_isp_ctx_user_dump_active_requests(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut req: *mut cam_ctx_request = ((dump_struct) as *mut cam_ctx_request);
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(req)).request_id;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 6000
unsafe extern "C" fn __cam_isp_ctx_dump_req_info(mut ctx: *mut cam_context, mut req: *mut cam_ctx_request, mut dump_args: *mut cam_common_hw_dump_args) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut min_len: u32 = 0 as u32;
    let mut remain_len: u64 = 0 as u64;
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (((((!(!(req).is_null()))) || ((!(!(ctx).is_null()))))) || ((!(!(dump_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6013 as i32), ((b"Invalid parameters %pK %pK %pK\0".as_ptr()) as *const u8), req, ctx, dump_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    if (((*(dump_args)).buf_len) <= ((*(dump_args)).offset)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6021 as i32), ((b"Dump buffer overshoot len %zu offset %zu, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(dump_args)).buf_len, (*(dump_args)).offset, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((28 as i32)).wrapping_neg();
    }
    remain_len = (((*(dump_args)).buf_len).wrapping_sub((*(dump_args)).offset));
    min_len = (((((144u64)).wrapping_add((((((((((2 as i32)) as u32)).wrapping_mul((*(req_isp)).num_fence_map_out))) as u64)).wrapping_mul((8u64)))))) as u32);
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6033 as i32), ((b"Dump buffer exhaust remain %zu min %u, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), remain_len, min_len, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((28 as i32)).wrapping_neg();
    }
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_req_list), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *mut core::ffi::c_void), (8u64), ((b"ISP_OUT_FENCE_PENDING_REQUESTS:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6043 as i32), ((b"CAM_ISP_CONTEXT:Pending request dump failed, rc:%d, ctx:%u, link:0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return rc;
    }
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_req_list), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *mut core::ffi::c_void), (8u64), ((b"ISP_OUT_FENCE_APPLIED_REQUESTS:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6053 as i32), ((b"CAM_ISP_CONTEXT: Applied request dump failed, rc:%d, ctx:%u, link:0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return rc;
    }
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_req_list), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *mut core::ffi::c_void), (8u64), ((b"ISP_OUT_FENCE_ACTIVE_REQUESTS:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6063 as i32), ((b"CAM_ISP_CONTEXT: Active request dump failed, rc:%d, ctx:%u, link:0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return rc;
    }
    if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_2; }
                        rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_active_requests), ((req) as *mut core::ffi::c_void), (8u64), ((b"ISP_OUT_FENCE_REQUEST_ACTIVE.%s.%u.%d:\0".as_ptr()) as *const u8), __cam_isp_ife_sfe_resource_handle_id_to_type(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).resource_handle), (*((((&raw mut ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).image_buf_addr)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_req_info\0".as_ptr()) as *const u8), (6084 as i32), ((b"CAM_ISP_CONTEXT DUMP_REQ_INFO: Dump failed, rc: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            return rc;
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 6094
unsafe extern "C" fn cam_isp_ctx_user_dump_timer(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut cur_time: i64 = 0 as i64;
    req = ((dump_struct) as *mut cam_ctx_request);
    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
    cur_time = ktime_get();
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(req)).request_id;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((ns_to_timespec64((*((((&raw mut (*(req_isp)).event_timestamp)) as *mut i64)).wrapping_offset(((1 as i32)) as isize)))).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (ns_to_timespec64((*((((&raw mut (*(req_isp)).event_timestamp)) as *mut i64)).wrapping_offset(((1 as i32)) as isize)))).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((ns_to_timespec64(cur_time)).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (ns_to_timespec64(cur_time)).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    return ((addr) as *mut core::ffi::c_void);
}

// source line 6118
unsafe extern "C" fn cam_isp_ctx_user_dump_stream_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut addr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    ctx = ((dump_struct) as *mut cam_context);
    addr = ((addr_ptr) as *mut i32);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(ctx)).ctx_id) as i32);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(ctx)).dev_hdl;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(ctx)).link_hdl;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 6135
unsafe extern "C" fn __cam_isp_ctx_dump_in_top_state(mut ctx: *mut cam_context, mut dump_info: *mut cam_req_mgr_dump_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dump_only_event_record: bool = false;
    let mut buf_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cur_time: i64 = 0 as i64;
    let mut min_len: u32 = 0 as u32;
    let mut diff: u64 = 0 as u64;
    let mut cpu_addr: u64 = 0 as u64;
    let mut req_type: u8 = 0 as u8;
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ife_dump_args: cam_hw_dump_args = core::mem::zeroed::<cam_hw_dump_args>();
    let mut dump_args: cam_common_hw_dump_args = core::mem::zeroed::<cam_common_hw_dump_args>();
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    '__lbl_end: {
        '__lbl_hw_dump: {
            rc = (0 as i32);
            dump_only_event_record = ((0 as i32)) != 0;
            req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
            rc = cam_mem_get_cpu_buf((((*(dump_info)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6161 as i32), ((b"Invalid handle %u rc %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(dump_info)).buf_handle, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                return rc;
            }
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(req)).request_id) == ((*(dump_info)).req_id)) {
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6170 as i32), ((b"isp dump active list req: %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(dump_info)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        req_type = (((97 as i32)) as u8);
                        break '__lbl_hw_dump;
                    }
                }
            }
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((*(req)).request_id) == ((*(dump_info)).req_id)) {
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6179 as i32), ((b"isp dump wait list req: %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(dump_info)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        req_type = (((119 as i32)) as u8);
                        break '__lbl_hw_dump;
                    }
                }
            }
            {
                { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((*(req)).request_id) == ((*(dump_info)).req_id)) {
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6189 as i32), ((b"isp dump pending list req: %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(dump_info)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        req_type = (((112 as i32)) as u8);
                        break '__lbl_hw_dump;
                    }
                }
            }
            ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
            __cam_isp_ctx_print_event_record(ctx_isp);
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
            return (0 as i32);
        } // label: hw_dump
        if ((buf_len) <= ((*(dump_info)).offset)) {
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6205 as i32), ((b"Dump buffer overshoot len %zu offset %zu, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), buf_len, (*(dump_info)).offset, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        remain_len = ((buf_len).wrapping_sub((*(dump_info)).offset));
        min_len = (((184 as u64)) as u32);
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6217 as i32), ((b"Dump buffer exhaust remain %zu min %u, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), remain_len, min_len, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        cur_time = ktime_get();
        diff = ((ktime_us_delta((*((((&raw mut (*(req_isp)).event_timestamp)) as *mut i64)).wrapping_offset(((1 as i32)) as isize)), cur_time)) as u64);
        __cam_isp_ctx_print_event_record(ctx_isp);
        if ((diff) < ((((100000 as i32)) as u64))) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6232 as i32), ((b"req %lld found no error, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            dump_only_event_record = ((1 as i32)) != 0;
        }
        (dump_args).req_id = (*(dump_info)).req_id;
        (dump_args).cpu_addr = cpu_addr;
        (dump_args).buf_len = buf_len;
        (dump_args).offset = (*(dump_info)).offset;
        (dump_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        rc = cam_common_user_dump_helper((((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_timer), ((req) as *mut core::ffi::c_void), (8u64), ((b"ISP_CTX_DUMP.%c:\0".as_ptr()) as *const u8), ((req_type) as i32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6247 as i32), ((b"Time dump fail %lld, rc: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        (*(dump_info)).offset = (dump_args).offset;
        min_len = (((164 as u64)) as u32);
        remain_len = ((buf_len).wrapping_sub((*(dump_info)).offset));
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6258 as i32), ((b"Dump buffer exhaust remain %zu min %u, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), remain_len, min_len, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
            return ((28 as i32)).wrapping_neg();
        }
        (*(ctx)).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        if ((*((*(ctx)).hw_mgr_intf)).hw_dump).is_some() {
            rc = cam_common_user_dump_helper((((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void), Some(cam_isp_ctx_user_dump_stream_info), ((ctx) as *mut core::ffi::c_void), (4u64), ((b"ISP_STREAM_INFO_FROM_CTX:\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6274 as i32), ((b"ISP CTX stream info dump fail %lld, rc: %d, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                break '__lbl_end;
            }
            (*(dump_info)).offset = (dump_args).offset;
            remain_len = ((buf_len).wrapping_sub((*(dump_info)).offset));
            if ((remain_len) < (((min_len) as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6283 as i32), ((b"Dump buffer exhaust remain %zu min %u, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), remain_len, min_len, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
                return ((28 as i32)).wrapping_neg();
            }
            (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
            (hw_cmd_args).cmd_type = (0 as u32);
            (isp_hw_cmd_args).cmd_type = (((9 as i32)) as u32);
            (isp_hw_cmd_args).cmd_data = (((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void);
            ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6300 as i32), ((b"IFE HW MGR stream info dump fail %lld, rc: %d, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                break '__lbl_end;
            }
            (*(dump_info)).offset = (dump_args).offset;
        }
        rc = __cam_isp_ctx_dump_event_record(ctx_isp, (((&raw mut (dump_args))) as *mut cam_common_hw_dump_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6311 as i32), ((b"Event record dump fail %lld, rc: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        (*(dump_info)).offset = (dump_args).offset;
        if dump_only_event_record {
            break '__lbl_end;
        }
        rc = __cam_isp_ctx_user_dump_state_monitor_array(ctx_isp, (((&raw mut (dump_args))) as *mut cam_common_hw_dump_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6323 as i32), ((b"Dump event fail %lld, rc: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        rc = __cam_isp_ctx_dump_req_info(ctx, req, (((&raw mut (dump_args))) as *mut cam_common_hw_dump_args));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_dump_in_top_state\0".as_ptr()) as *const u8), (6331 as i32), ((b"Dump Req info fail %lld, rc: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        (*(dump_info)).offset = (dump_args).offset;
        if ((*((*(ctx)).hw_mgr_intf)).hw_dump).is_some() {
            (ife_dump_args).offset = (dump_args).offset;
            (ife_dump_args).request_id = (*(dump_info)).req_id;
            (ife_dump_args).buf_handle = (*(dump_info)).buf_handle;
            (ife_dump_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_dump).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (ife_dump_args))) as *mut cam_hw_dump_args)) as *mut core::ffi::c_void));
            (*(dump_info)).offset = (ife_dump_args).offset;
        }
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return rc;
    } // label: end
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 6356
unsafe extern "C" fn __cam_isp_ctx_flush_req_in_flushed_state(mut ctx: *mut cam_context, mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    '__lbl_end: {
        if (((*(flush_req)).req_id) > ((((*(ctx)).last_flush_req) as u64))) {
            (*(ctx)).last_flush_req = (((*(flush_req)).req_id) as u32);
        }
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        (*(ctx_isp)).standby_en = (*(flush_req)).enable_sensor_standby;
        if (((*(flush_req)).r#type) == ((0 as u32))) {
            if (((*(ctx)).state) <= ((((3 as i32)) as u32))) {
                (*(ctx)).state = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            (*(ctx)).state = (((4 as i32)) as u32);
            (*(ctx_isp)).substate_activated = (((6 as i32)) as u32);
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_flush_req_in_flushed_state\0".as_ptr()) as *const u8), (6381 as i32), ((b"Last request id to flush is %lld, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(flush_req)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx)).last_flush_req = (((*(flush_req)).req_id) as u32);
            __cam_isp_ctx_trigger_reg_dump((((2 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head), flush_req);
            }
            if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).active_req_list)) as *mut list_head), flush_req);
            }
            (*(ctx_isp)).active_req_cnt = (0 as i32);
            if (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), flush_req);
            }
            (*(ctx_isp)).init_received = ((0 as i32)) != 0;
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        }
    } // label: end
    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
    (*(ctx_isp)).congestion_cnt = (0 as u32);
    (*(ctx_isp)).sof_dbg_irq_en = ((0 as i32)) != 0;
    (*(ctx_isp)).num_inits_post_flush = (0 as u32);
    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
    0 as i32
}

// source line 6423
unsafe extern "C" fn __cam_isp_ctx_flush_req(mut ctx: *mut cam_context, mut req_list: *mut list_head, mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut tmp: i32 = (0 as i32);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    INIT_LIST_HEAD((((&raw mut (flush_list))) as *mut list_head));
    if (list_empty(((req_list) as *const list_head))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6438 as i32), ((b"request list is empty, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6443 as i32), ((b"no request to cancel(lastapplied:%lld cancel:%lld),ctx:%u link:0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).last_applied_req_id, (*(flush_req)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        } else {
            return (0 as i32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6450 as i32), ((b"Flush [%u] in progress for req_id %llu, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(flush_req)).r#type, (*(flush_req)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    {
        { { let __v: *mut cam_ctx_request = { {
}
((((((((*(req_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), ((req_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(flush_req)).r#type) == ((((1 as i32)) as u32))) {
                if (((*(req)).request_id) != ((*(flush_req)).req_id)) {
                    continue '__kf_loop_1;
                } else {
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (flush_list))) as *mut list_head));
                    __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((7 as i32)) as u32), (*(req)).request_id);
                    break '__kf_loop_1;
                }
            }
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (flush_list))) as *mut list_head));
            __cam_isp_ctx_update_state_monitor_array(ctx_isp, (((7 as i32)) as u32), (*(req)).request_id);
        }
    }
    if (list_empty((((((&raw mut (flush_list))) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6478 as i32), ((b"flush list is empty, flush type %d for req %llu, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(flush_req)).r#type, (*(flush_req)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return (0 as i32);
    }
    {
        { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (flush_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (flush_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_3; }
                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6492 as i32), ((b"Flush req 0x%llx, fence %d, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((57 as i32)) as u32));
                        if (rc) != 0 {
                            tmp = ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id;
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6501 as i32), ((b"signal fence %d failed, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), tmp, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
                        }
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id = ((1 as i32)).wrapping_neg();
                    }
                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((4 as i32)) as u32), (((57 as i32)) as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_req\0".as_ptr()) as *const u8), (6517 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                    }
                }
            }
            (*(req_isp)).reapply_type = (0 as u32);
            (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
        }
    }
    return (0 as i32);
}

// source line 6533
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_reset_fcg_tracker(mut ctx: *mut cam_context) {
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut skip_info: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    ((*(ctx_isp)).fcg_tracker).sum_skipped = (0 as u32);
    ((*(ctx_isp)).fcg_tracker).num_skipped = (0 as u32);
    {
        skip_info = { {
}
((((((((*((((&raw mut ((*(ctx_isp)).fcg_tracker).skipped_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(skip_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; skip_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(skip_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ctx_isp)).fcg_tracker).skipped_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(skip_info)).num_frame_skipped = (0 as u32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reset_fcg_tracker\0".as_ptr()) as *const u8), (6547 as i32), ((b"Reset FCG skip info on ctx %u link: %x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
}

// source line 6550
unsafe extern "C" fn __cam_isp_ctx_flush_req_in_top_state(mut ctx: *mut cam_context, mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut stop_isp: cam_isp_stop_args = core::mem::zeroed::<cam_isp_stop_args>();
    let mut stop_args: cam_hw_stop_args = core::mem::zeroed::<cam_hw_stop_args>();
    let mut reset_args: cam_hw_reset_args = core::mem::zeroed::<cam_hw_reset_args>();
    let mut timer: cam_req_mgr_timer_notify = core::mem::zeroed::<cam_req_mgr_timer_notify>();
    '__lbl_end: {
        rc = (0 as i32);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        (*(ctx_isp)).standby_en = (*(flush_req)).enable_sensor_standby;
        __cam_isp_ctx_reset_fcg_tracker(ctx);
        if (((*(flush_req)).r#type) == ((0 as u32))) {
            if (((*(ctx)).state) <= ((((3 as i32)) as u32))) {
                (*(ctx)).state = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            (*(ctx)).state = (((4 as i32)) as u32);
            (*(ctx_isp)).substate_activated = (((6 as i32)) as u32);
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6579 as i32), ((b"Last request id to flush is %lld, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(flush_req)).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx)).last_flush_req = (((*(flush_req)).req_id) as u32);
            __cam_isp_ctx_trigger_reg_dump((((2 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
            (stop_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            (stop_isp).hw_stop_cmd = (((1 as i32)) as u32);
            (stop_isp).stop_only = ((1 as i32)) != 0;
            (stop_isp).is_internal_stop = ((0 as i32)) != 0;
            (stop_isp).standby_en = (*(ctx_isp)).standby_en;
            (stop_args).args = (((((&raw mut (stop_isp))) as *mut cam_isp_stop_args)) as *mut core::ffi::c_void);
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_stop).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (stop_args))) as *mut cam_hw_stop_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6594 as i32), ((b"Failed to stop HW in Flush rc: %d, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6597 as i32), ((b"Stop HW complete. Reset HW next.Ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6599 as i32), ((b"Flush wait and active lists, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            if ((!((*(ctx)).ctx_crm_intf).is_null()) && (((*((*(ctx)).ctx_crm_intf)).notify_timer).is_some())) {
                (timer).link_hdl = (*(ctx)).link_hdl;
                (timer).dev_hdl = (*(ctx)).dev_hdl;
                (timer).state = ((0 as i32)) != 0;
                (((*((*(ctx)).ctx_crm_intf)).notify_timer).unwrap_unchecked())((((&raw mut (timer))) as *mut cam_req_mgr_timer_notify));
            }
            spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head), flush_req);
            }
            if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).active_req_list)) as *mut list_head), flush_req);
            }
            (*(ctx_isp)).active_req_cnt = (0 as i32);
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            (reset_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_reset).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (reset_args))) as *mut cam_hw_reset_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6625 as i32), ((b"Failed to reset HW rc: %d, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
            (*(ctx_isp)).init_received = ((0 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req_in_top_state\0".as_ptr()) as *const u8), (6630 as i32), ((b"Flush pending list, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), flush_req);
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    } // label: end
    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
    (*(ctx_isp)).congestion_cnt = (0 as u32);
    (*(ctx_isp)).sof_dbg_irq_en = ((0 as i32)) != 0;
    (*(ctx_isp)).num_inits_post_flush = (0 as u32);
    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    return rc;
    0 as i32
}

// source line 6652
unsafe extern "C" fn __cam_isp_ctx_flush_req_in_ready(mut ctx: *mut cam_context, mut flush_req: *mut cam_req_mgr_flush_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req_in_ready\0".as_ptr()) as *const u8), (6659 as i32), ((b"try to flush pending list, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    rc = __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), flush_req);
    if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        (*(ctx)).state = (((2 as i32)) as u32);
    }
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_req_in_ready\0".as_ptr()) as *const u8), (6671 as i32), ((b"Flush request in ready state. next state %d, ctx_id:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 6788
unsafe extern "C" fn __cam_isp_ctx_rdi_only_sof_in_top_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
    let mut request_id: u64 = (0 as u64);
    if (!(!(evt_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8), (6798 as i32), ((b"in valid sof event data, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8), (6805 as i32), ((b"frame id: %lld time stamp:0x%llx, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (((*(ctx_isp)).active_req_cnt) <= ((2 as i32))) {
        __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
        if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                request_id = (*(req)).request_id;
                (*(ctx_isp)).reported_req_id = ((request_id) as i64);
            }
        }
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8), (6835 as i32), ((b"Can not notify SOF to CRM, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
    }
    if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
        (*(ctx_isp)).substate_activated = (0 as u32);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8), (6842 as i32), ((b"Still need to wait for the buf done, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_top_state\0".as_ptr()) as *const u8), (6846 as i32), ((b"next Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 6850
unsafe extern "C" fn __cam_isp_ctx_rdi_only_sof_in_applied_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
    if (!(!(evt_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_applied_state\0".as_ptr()) as *const u8), (6856 as i32), ((b"in valid sof event data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_applied_state\0".as_ptr()) as *const u8), (6863 as i32), ((b"frame id: %lld time stamp:0x%llx\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val);
 };
}
 };
    (*(ctx_isp)).substate_activated = (((4 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_applied_state\0".as_ptr()) as *const u8), (6868 as i32), ((b"next Substate[%s]\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated));
 };
}
 };
    return (0 as i32);
}

// source line 6873
unsafe extern "C" fn __cam_isp_ctx_rdi_only_sof_in_bubble_applied(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_sof_event_data);
    let mut request_id: u64 = 0 as u64;
    '__lbl_end: {
        ctx = (*(ctx_isp)).base;
        sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
        request_id = (0 as u64);
        if ((((((*(ctx_isp)).bubble_recover_dis) as i32)) != 0) && ((!((*(ctx_isp)).sfe_en)))) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6883 as i32), ((b"Bubble Recovery Disabled\0".as_ptr()) as *const u8));
 };
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, (0 as u64), (0 as u32));
            return (0 as i32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6896 as i32), ((b"frame id: %lld time stamp:0x%llx, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6903 as i32), ((b"frame id: %lld time stamp:0x%llx, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6911 as i32), ((b"No wait request, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx_isp)).substate_activated = (0 as u32);
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            break '__lbl_end;
        }
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        (*(req_isp)).bubble_detected = ((1 as i32)) != 0;
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6925 as i32), ((b"Ctx:%u link: 0x%x Report Bubble flag %d req id:%lld\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req_isp)).bubble_report, (*(req)).request_id);
 };
 };
        (*(req_isp)).reapply_type = (((2 as i32)) as u32);
        (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
        if ((*(req_isp)).bubble_report) != 0 {
            __cam_isp_ctx_notify_error_util((((1 as i32)) as u32), (((1 as i32)) as u32), (*(req)).request_id, ctx_isp);
            atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (1 as i32));
        } else {
            (*(req_isp)).bubble_report = (0 as i32);
        }
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
        { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6945 as i32), ((b"move request %lld to active list(cnt = %d), ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (!(((*(req_isp)).bubble_report) != 0)) {
            if (((*(req)).request_id) > ((((*(ctx_isp)).reported_req_id) as u64))) {
                request_id = (*(req)).request_id;
                (*(ctx_isp)).reported_req_id = ((request_id) as i64);
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (((1 as i32)) as u32));
            } else {
                __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
            }
        } else {
            __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        }
        (*(ctx_isp)).substate_activated = (((3 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_applied\0".as_ptr()) as *const u8), (6964 as i32), ((b"next Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 6969
unsafe extern "C" fn __cam_isp_ctx_rdi_only_sof_in_bubble_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut sof_event_data: *mut cam_isp_hw_sof_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_sof_event_data);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut request_id: u64 = 0 as u64;
    let mut last_cdm_done_req: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        ctx = (*(ctx_isp)).base;
        sof_event_data = ((evt_data) as *mut cam_isp_hw_sof_event_data);
        request_id = (0 as u64);
        last_cdm_done_req = (0 as u64);
        rc = (0 as i32);
        if (!(!(evt_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (6985 as i32), ((b"in valid sof event data, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        __cam_isp_ctx_update_sof_ts_util(sof_event_data, ctx_isp);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (6991 as i32), ((b"frame id: %lld time stamp:0x%llx, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            if (list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (6997 as i32), ((b"No available active req in bubble, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(ctx_isp)).last_sof_timestamp) == ((*(ctx_isp)).sof_timestamp_val)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7008 as i32), ((b"Tasklet delay detected! Bubble frame: %lld check skipped, sof_timestamp: %lld, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).frame_id, (*(ctx_isp)).sof_timestamp_val, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                break '__lbl_end;
            }
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            if (*(req_isp)).bubble_detected {
                (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((6 as i32)) as u32);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7027 as i32), ((b"HW command failed, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    return rc;
                }
                last_cdm_done_req = ((isp_hw_cmd_args).u).last_cdm_done;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7033 as i32), ((b"last_cdm_done req: %d ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), last_cdm_done_req, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if ((last_cdm_done_req) >= ((*(req)).request_id)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7038 as i32), ((b"CDM callback detected for req: %lld, possible buf_done delay, waiting for buf_done, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    if (((*(req_isp)).num_fence_map_out) == ((*(req_isp)).num_deferred_acks)) {
                        __cam_isp_handle_deferred_buf_done(ctx_isp, req, ((1 as i32)) != 0, (((3 as i32)) as u32), (((52 as i32)) as u32));
                        __cam_isp_ctx_handle_buf_done_for_req_list(ctx_isp, req);
                    }
                    break '__lbl_end;
                } else {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7053 as i32), ((b"CDM callback not happened for req: %lld, possible CDM stuck or workqueue delay, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    (*(req_isp)).num_acked = (0 as u32);
                    (*(req_isp)).num_deferred_acks = (0 as u32);
                    (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
                    (*(req_isp)).cdm_reset_before_apply = ((1 as i32)) != 0;
                    list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
                    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
                    { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7065 as i32), ((b"Move active req: %lld to pending list(cnt = %d) [bubble re-apply],ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                }
                break '__lbl_end;
            }
        }
        '__kf_loop_1: while (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7082 as i32), ((b"signal fence in active list. fence num %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_2; }
                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                        cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                    }
                    if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                        rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((3 as i32)) as u32), (((52 as i32)) as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7101 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                        ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                    }
                }
            }
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    } // label: end
    __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
    __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
    if (!((atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        (*(ctx_isp)).substate_activated = (0 as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_sof_in_bubble_state\0".as_ptr()) as *const u8), (7133 as i32), ((b"next Substate[%s], ctx %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    (*(ctx_isp)).last_sof_timestamp = (*(ctx_isp)).sof_timestamp_val;
    return (0 as i32);
    0 as i32
}

// source line 7140
unsafe extern "C" fn __cam_isp_ctx_rdi_only_reg_upd_in_bubble_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (*(ctx_isp)).base;
    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_rdi_only_reg_upd_in_bubble_state\0".as_ptr()) as *const u8), (7150 as i32), ((b"Received RUP for Bubble Request, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    return (0 as i32);
}

// source line 7155
unsafe extern "C" fn __cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state(mut ctx_isp: *mut cam_isp_context, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut request_id: u64 = 0 as u64;
    '__lbl_error: {
        req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
        ctx = (*(ctx_isp)).base;
        request_id = (0 as u64);
        (*(ctx_isp)).substate_activated = (((2 as i32)) as u32);
        if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state\0".as_ptr()) as *const u8), (7167 as i32), ((b"Reg upd ack with no waiting request, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_error;
        }
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        request_id = (if ((((*(req_isp)).hw_update_data).packet_opcode_type) == ((((1 as i32)) as u32))) { (0 as u64) } else { (*(req)).request_id });
        if (((*(req_isp)).num_fence_map_out) != ((0 as u32))) {
            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state\0".as_ptr()) as *const u8), (7185 as i32), ((b"move request %lld to active list(cnt = %d), ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            request_id = (*(req)).request_id;
        } else {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state\0".as_ptr()) as *const u8), (7194 as i32), ((b"move active req %lld to free list(cnt=%d), ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        }
        __cam_isp_ctx_notify_trigger_util((1 as i32), ctx_isp);
        if (request_id) != 0 {
            (*(ctx_isp)).reported_req_id = ((request_id) as i64);
        }
        __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_reg_upd_in_bubble_applied_state\0".as_ptr()) as *const u8), (7206 as i32), ((b"next Substate[%s], ctx %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        __cam_isp_ctx_update_event_record(ctx_isp, (((3 as i32)) as u32), req, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        return (0 as i32);
    } // label: error
    __cam_isp_ctx_send_sof_timestamp(ctx_isp, request_id, (0 as u32));
    __cam_isp_ctx_update_event_record(ctx_isp, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (*(ctx_isp)).substate_activated = (0 as u32);
    return (0 as i32);
    0 as i32
}

// source line 7292
unsafe extern "C" fn __cam_isp_ctx_rdi_only_apply_req_top_state(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_apply_req_top_state\0".as_ptr()) as *const u8), (7301 as i32), ((b"current Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    rc = __cam_isp_ctx_apply_req_in_activated_state(ctx, apply, (((1 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_rdi_only_apply_req_top_state\0".as_ptr()) as *const u8), (7306 as i32), ((b"new Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_rdi_only_apply_req_top_state\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_rdi_only_apply_req_top_state\0".as_ptr()) as *const u8), (7313 as i32), ((b"ctx_id:%u link: 0x%x Apply failed in Substate[%s], rc %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), rc);
 };
 };
    }
    return rc;
}

// source line 7369
unsafe extern "C" fn __cam_isp_ctx_flush_dev_in_top_state(mut ctx: *mut cam_context, mut cmd: *mut cam_flush_dev_cmd) -> i32 {
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut flush_req: cam_req_mgr_flush_request = core::mem::zeroed::<cam_req_mgr_flush_request>();
    if (!((*(ctx_isp)).offline_context)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_dev_in_top_state\0".as_ptr()) as *const u8), (7377 as i32), ((b"flush dev only supported in offline context,ctx: %u, link:0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (flush_req).r#type = (((if (((*(cmd)).flush_type) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    (flush_req).req_id = (((*(cmd)).req_id) as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_flush_dev_in_top_state\0".as_ptr()) as *const u8), (7386 as i32), ((b"offline flush (type:%u, req:%lu), ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (flush_req).r#type, (flush_req).req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    match (((*(ctx)).state) as i128) {
        2 | 5 => '__kf_sw_1: {
            return __cam_isp_ctx_flush_req_in_top_state(ctx, (((&raw mut (flush_req))) as *mut cam_req_mgr_flush_request));
        },
        3 => '__kf_sw_1: {
            return __cam_isp_ctx_flush_req_in_ready(ctx, (((&raw mut (flush_req))) as *mut cam_req_mgr_flush_request));
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_flush_dev_in_top_state\0".as_ptr()) as *const u8), (7396 as i32), ((b"flush dev in wrong state: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 7401
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_free_fcg_config(mut ctx_isp: *mut cam_isp_context, mut req_isp: *mut cam_isp_ctx_req) {
    let mut fcg_caps: *mut cam_isp_fcg_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_caps);
    let mut fcg_info: *mut cam_isp_fcg_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_info);
    let mut fcg_ch_ctx_internal: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut max_fcg_ch_ctx: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    fcg_caps = ((*(ctx_isp)).fcg_tracker).fcg_caps;
    fcg_info = (((&raw mut ((*(req_isp)).hw_update_data).fcg_info)) as *mut cam_isp_fcg_config_info);
    max_fcg_ch_ctx = (*(fcg_caps)).max_ife_fcg_ch_ctx;
    fcg_ch_ctx_internal = ((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs;
    if !(fcg_ch_ctx_internal).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (max_fcg_ch_ctx))) { break '__kf_loop_1; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs) as *const core::ffi::c_void)); } });
                ((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_predict_fcg_config_internal);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs) as *const core::ffi::c_void)); } });
        ((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    }
    max_fcg_ch_ctx = (*(fcg_caps)).max_sfe_fcg_ch_ctx;
    fcg_ch_ctx_internal = ((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs;
    if !(fcg_ch_ctx_internal).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (max_fcg_ch_ctx))) { break '__kf_loop_2; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs) as *const core::ffi::c_void)); } });
                ((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_predict_fcg_config_internal);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs) as *const core::ffi::c_void)); } });
        ((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    }
}

// source line 7443
unsafe extern "C" fn __cam_isp_ctx_free_mem_hw_entries(mut ctx: *mut cam_context) {
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut i: i32 = 0 as i32;
    if !((*(ctx)).out_map_entries).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).out_map_entries).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).out_map_entries) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).out_map_entries) as *const core::ffi::c_void)); } });
        (*(ctx)).out_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_fence_map_entry);
    }
    if !((*(ctx)).in_map_entries).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).in_map_entries).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).in_map_entries) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).in_map_entries) as *const core::ffi::c_void)); } });
        (*(ctx)).in_map_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_fence_map_entry);
    }
    if !((*(ctx)).hw_update_entry).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_3; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                (*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx)).hw_update_entry) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx)).hw_update_entry) as *const core::ffi::c_void)); } });
        (*(ctx)).hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_update_entry);
    }
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    if !(ctx_isp).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_4; }
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).deferred_fence_map_index) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).deferred_fence_map_index) as *const core::ffi::c_void)); } });
                ((*((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).deferred_fence_map_index = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            }
        }
    }
    (*(ctx)).max_out_map_entries = (0 as u32);
    (*(ctx)).max_in_map_entries = (0 as u32);
    (*(ctx)).max_hw_update_entries = (0 as u32);
    if ((!(ctx_isp).is_null()) && (!(((*(ctx_isp)).fcg_tracker).fcg_caps).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_5; }
                req_isp = (((((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))) as *mut cam_isp_ctx_req);
                __cam_isp_ctx_free_fcg_config(ctx_isp, req_isp);
            }
        }
    }
}

// source line 7500
unsafe extern "C" fn __cam_isp_ctx_release_hw_in_top_state(mut ctx: *mut cam_context, mut cmd: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rel_arg: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut flush_req: cam_req_mgr_flush_request = core::mem::zeroed::<cam_req_mgr_flush_request>();
    let mut i: i32 = 0 as i32;
    if !((*(ctx_isp)).hw_ctx).is_null() {
        (rel_arg).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (rel_arg))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
        (*(ctx_isp)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_hw_in_top_state\0".as_ptr()) as *const u8), (7517 as i32), ((b"No hw resources acquired for ctx[%u], link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    (*(ctx)).last_flush_req = (0 as u32);
    (*(ctx_isp)).custom_enabled = ((0 as i32)) != 0;
    (*(ctx_isp)).use_frame_header_ts = ((0 as i32)) != 0;
    (*(ctx_isp)).use_default_apply = ((0 as i32)) != 0;
    (*(ctx_isp)).frame_id = (0 as u64);
    (*(ctx_isp)).active_req_cnt = (0 as i32);
    (*(ctx_isp)).reported_req_id = (0 as i64);
    (*(ctx_isp)).reported_frame_id = (0 as u64);
    (*(ctx_isp)).hw_acquired = ((0 as i32)) != 0;
    (*(ctx_isp)).init_received = ((0 as i32)) != 0;
    (*(ctx_isp)).init_pending_req_cnt = (0 as u32);
    (*(ctx_isp)).support_consumed_addr = ((0 as i32)) != 0;
    (*(ctx_isp)).aeb_enabled = ((0 as i32)) != 0;
    (*(ctx_isp)).sfe_en = ((0 as i32)) != 0;
    (*(ctx_isp)).bubble_recover_dis = ((0 as i32)) != 0;
    ((*(ctx_isp)).req_info).last_bufdone_req_id = (0 as i64);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_isp)).vfe_bus_comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_isp)).vfe_bus_comp_grp) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_isp)).sfe_bus_comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_isp)).sfe_bus_comp_grp) as *const core::ffi::c_void)); } });
    (*(ctx_isp)).vfe_bus_comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
    (*(ctx_isp)).sfe_bus_comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context_comp_record);
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        }
    }
    if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_release_hw_in_top_state\0".as_ptr()) as *const u8), (7552 as i32), ((b"Active list is not empty, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    (flush_req).r#type = (0 as u32);
    (flush_req).link_hdl = (*(ctx)).link_hdl;
    (flush_req).dev_hdl = (*(ctx)).dev_hdl;
    (flush_req).req_id = (0 as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_release_hw_in_top_state\0".as_ptr()) as *const u8), (7561 as i32), ((b"try to flush pending list, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    rc = __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), (((&raw mut (flush_req))) as *mut cam_req_mgr_flush_request));
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    __cam_isp_ctx_free_mem_hw_entries(ctx);
    cam_req_mgr_workq_destroy((((&raw mut (*(ctx_isp)).workq)) as *mut *mut cam_req_mgr_core_workq));
    (*(ctx)).state = (((2 as i32)) as u32);
    trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_release_hw_in_top_state\0".as_ptr()) as *const u8), (7571 as i32), ((b"Release device success[%u] link: 0x%x next state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
}
 };
    return rc;
}

// source line 7576
unsafe extern "C" fn __cam_isp_ctx_release_dev_in_top_state(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rel_arg: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut flush_req: cam_req_mgr_flush_request = core::mem::zeroed::<cam_req_mgr_flush_request>();
    if ((!(cmd).is_null()) && (!((*(ctx_isp)).hw_ctx).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_dev_in_top_state\0".as_ptr()) as *const u8), (7588 as i32), ((b"releasing hw, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        __cam_isp_ctx_release_hw_in_top_state(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if !((*(ctx_isp)).hw_ctx).is_null() {
        (rel_arg).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (rel_arg))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
        (*(ctx_isp)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    cam_common_release_evt_params((*(ctx)).dev_hdl);
    memset((((((&raw mut (*(ctx_isp)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (*(ctx)).session_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).dev_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).link_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).ctx_crm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    (*(ctx)).last_flush_req = (0 as u32);
    (*(ctx_isp)).frame_id = (0 as u64);
    (*(ctx_isp)).active_req_cnt = (0 as i32);
    (*(ctx_isp)).reported_req_id = (0 as i64);
    (*(ctx_isp)).reported_frame_id = (0 as u64);
    (*(ctx_isp)).hw_acquired = ((0 as i32)) != 0;
    (*(ctx_isp)).init_received = ((0 as i32)) != 0;
    (*(ctx_isp)).init_pending_req_cnt = (0 as u32);
    (*(ctx_isp)).offline_context = ((0 as i32)) != 0;
    (*(ctx_isp)).vfps_aux_context = ((0 as i32)) != 0;
    (*(ctx_isp)).rdi_only_context = ((0 as i32)) != 0;
    ((*(ctx_isp)).req_info).last_bufdone_req_id = (0 as i64);
    (*(ctx_isp)).v4l2_event_sub_ids = (0 as u32);
    (*(ctx_isp)).resume_hw_in_flushed = ((0 as i32)) != 0;
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        }
    }
    if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_dev_in_top_state\0".as_ptr()) as *const u8), (7631 as i32), ((b"Active list is not empty, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    (flush_req).r#type = (0 as u32);
    (flush_req).link_hdl = (*(ctx)).link_hdl;
    (flush_req).dev_hdl = (*(ctx)).dev_hdl;
    (flush_req).req_id = (0 as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_release_dev_in_top_state\0".as_ptr()) as *const u8), (7640 as i32), ((b"try to flush pending list, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    rc = __cam_isp_ctx_flush_req(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), (((&raw mut (flush_req))) as *mut cam_req_mgr_flush_request));
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    __cam_isp_ctx_free_mem_hw_entries(ctx);
    (*(ctx)).state = (((1 as i32)) as u32);
    trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_release_dev_in_top_state\0".as_ptr()) as *const u8), (7650 as i32), ((b"Release device success[%u] link: 0x%x next state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
}
 };
    return rc;
}

// source line 7654
unsafe extern "C" fn __cam_isp_ctx_config_dev_in_top_state(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut remain_len: u64 = 0 as u64;
    let mut cfg: cam_hw_prepare_update_args = core::mem::zeroed::<cam_hw_prepare_update_args>();
    let mut add_req: cam_req_mgr_add_request = core::mem::zeroed::<cam_req_mgr_add_request>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut packet_opcode: u32 = 0 as u32;
    let mut sfe_ch_ctx_fcg: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut ife_ch_ctx_fcg: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut kmd_buff: *mut cam_kmd_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_kmd_buf_info);
    '__lbl_free_req: {
        '__lbl_free_packet: {
            '__lbl_free_req_and_buf_tracker_list: {
                '__lbl_put_ref: {
                    rc = (0 as i32);
                    req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
                    packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                    remain_len = (0 as u64);
                    cfg = { let mut __init: cam_hw_prepare_update_args = core::mem::zeroed();
__init.packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
__init };
                    add_req = { let mut __init: cam_req_mgr_add_request = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
                    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                    packet_opcode = (0 as u32);
                    kmd_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_kmd_buf_info);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7673 as i32), ((b"get free request object......ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                    if (!((list_empty((((((&raw mut (*(ctx)).free_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                        req = { {
}
((((((((*((((&raw mut (*(ctx)).free_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                    }
                    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
                    if (!(!(req).is_null())) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7686 as i32), ((b"No more request obj free, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    if !((*(req)).packet).is_null() {
                        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7692 as i32), ((b"[%s][%d] Missing free request %llu local packet\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(req)).request_id);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_req;
                    }
                    req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                    remain_len = cam_context_parse_config_cmd(ctx, cmd, (((&raw mut (packet))) as *mut *mut cam_packet));
                    if IS_ERR_OR_NULL(((packet) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((packet) as *const core::ffi::c_void))) as i32);
                        break '__lbl_free_req;
                    }
                    if (cam_packet_util_validate_packet(packet, remain_len)) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7706 as i32), ((b"Invalid packet params\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_packet;
                    }
                    (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                    (hw_cmd_args).cmd_type = (0 as u32);
                    (isp_hw_cmd_args).cmd_type = (((5 as i32)) as u32);
                    (isp_hw_cmd_args).cmd_data = ((packet) as *mut core::ffi::c_void);
                    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7721 as i32), ((b"HW command failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        break '__lbl_free_packet;
                    }
                    packet_opcode = ((isp_hw_cmd_args).u).packet_op_code;
                    if ((((packet_opcode) == ((((2 as i32)) as u32)))) && (((((*(packet)).header).request_id) <= ((((*(ctx)).last_flush_req) as u64))))) {
                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7730 as i32), ((b"request %lld has been flushed, reject packet, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*(packet)).header).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((53 as i32)).wrapping_neg();
                        break '__lbl_free_packet;
                    } else {
                        if ((((((((packet_opcode) == ((((1 as i32)) as u32)))) && (((((*(packet)).header).request_id) <= ((((*(ctx)).last_flush_req) as u64)))))) && (((*(ctx)).last_flush_req) != 0))) && ((((*(packet)).header).request_id) != 0)) {
                            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7738 as i32), ((b"last flushed req is %lld, config dev(init) for req %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).last_flush_req, ((*(packet)).header).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            rc = ((53 as i32)).wrapping_neg();
                            break '__lbl_free_packet;
                        }
                    }
                    (cfg).packet = packet;
                    (cfg).remain_len = remain_len;
                    (cfg).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
                    (cfg).max_hw_update_entries = (*(ctx)).max_hw_update_entries;
                    (cfg).hw_update_entries = (*(req_isp)).cfg;
                    (cfg).max_out_map_entries = (*(ctx)).max_out_map_entries;
                    (cfg).max_in_map_entries = (*(ctx)).max_in_map_entries;
                    (cfg).out_map_entries = (*(req_isp)).fence_map_out;
                    (cfg).in_map_entries = (*(req_isp)).fence_map_in;
                    (cfg).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
                    (cfg).pf_data = (((&raw mut (*(req)).pf_data)) as *mut cam_hw_mgr_pf_request_info);
                    (cfg).num_out_map_entries = (0 as u32);
                    (cfg).num_in_map_entries = (0 as u32);
                    (cfg).init_pending_req_cnt = (*(ctx_isp)).init_pending_req_cnt;
                    (cfg).buf_tracker = (((&raw mut (*(req)).buf_tracker)) as *mut list_head);
                    sfe_ch_ctx_fcg = ((((*(req_isp)).hw_update_data).fcg_info).sfe_fcg_config).ch_ctx_fcg_configs;
                    ife_ch_ctx_fcg = ((((*(req_isp)).hw_update_data).fcg_info).ife_fcg_config).ch_ctx_fcg_configs;
                    memset((((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void), (0 as i32), (4368u64));
                    ((((*(req_isp)).hw_update_data).fcg_info).sfe_fcg_config).ch_ctx_fcg_configs = sfe_ch_ctx_fcg;
                    ((((*(req_isp)).hw_update_data).fcg_info).ife_fcg_config).ch_ctx_fcg_configs = ife_ch_ctx_fcg;
                    memset((((*(req_isp)).fence_map_out) as *mut core::ffi::c_void), (0 as i32), (((48u64)).wrapping_mul((((*(ctx)).max_out_map_entries) as u64))));
                    INIT_LIST_HEAD((cfg).buf_tracker);
                    rc = (((*((*(ctx)).hw_mgr_intf)).hw_prepare_update).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (cfg))) as *mut cam_hw_prepare_update_args)) as *mut core::ffi::c_void));
                    if ((rc) != ((0 as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7777 as i32), ((b"Prepare config packet failed in HW layer, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_free_req_and_buf_tracker_list;
                    }
                    if ((frame_interval_para) > ((((1 as i32)) as u32))) {
                        cam_isp_get_frame_batchsize(ctx, packet);
                    }
                    (*(req_isp)).num_cfg = (cfg).num_hw_update_entries;
                    (*(req_isp)).num_fence_map_out = (cfg).num_out_map_entries;
                    (*(req_isp)).num_fence_map_in = (cfg).num_in_map_entries;
                    (*(req_isp)).num_acked = (0 as u32);
                    (*(req_isp)).num_deferred_acks = (0 as u32);
                    (*(req_isp)).bubble_detected = ((0 as i32)) != 0;
                    (*(req_isp)).cdm_reset_before_apply = ((0 as i32)) != 0;
                    ((*(req_isp)).hw_update_data).packet = packet;
                    (*(req_isp)).is_reg_dump_triggered = ((0 as i32)) != 0;
                    ((*(req)).pf_data).req = ((req) as *mut core::ffi::c_void);
                    (*(req)).packet = ((packet) as *mut core::ffi::c_void);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_1; }
                            rc = cam_sync_get_obj_ref(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7804 as i32), ((b"Can't get ref for fence %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                break '__lbl_put_ref;
                            }
                            if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                                rc = cam_sync_get_obj_ref(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7814 as i32), ((b"Can't get ref for early fence %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                    break '__lbl_put_ref;
                                }
                            }
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7824 as i32), ((b"packet req-id:%lld, opcode:%d, num_entry:%d, num_fence_out: %d, num_fence_in: %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*(packet)).header).request_id, ((*(req_isp)).hw_update_data).packet_opcode_type, (*(req_isp)).num_cfg, (*(req_isp)).num_fence_map_out, (*(req_isp)).num_fence_map_in, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(req)).request_id = ((*(packet)).header).request_id;
                    (*(req)).status = (((1 as i32)) as u32);
                    if ((((*(req_isp)).hw_update_data).packet_opcode_type) == ((((1 as i32)) as u32))) {
                        if (((*(ctx)).state) < ((((5 as i32)) as u32))) {
                            if (((*(ctx_isp)).init_pending_req_cnt) < ((((1 as i32)) as u32))) {
                                rc = __cam_isp_ctx_enqueue_init_request(ctx, req);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7836 as i32), ((b"Enqueue INIT pkt failed, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                }
                                (*(ctx_isp)).init_received = ((1 as i32)) != 0;
                            } else {
                                if (((((*(ctx_isp)).init_pending_req_cnt) < ((((2 as i32)) as u32)))) && ((((*(ctx_isp)).max_delay) > ((((1 as i32)) as u32))))) {
                                    __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((1 as i32)) != 0);
                                    { let __lp = ((&raw mut (*(ctx_isp)).init_pending_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7845 as i32), ((b"Enqueue init req with count: %d, max_delay:%d, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).init_pending_req_cnt, (*(ctx_isp)).max_delay, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                } else {
                                    rc = ((22 as i32)).wrapping_neg();
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7851 as i32), ((b"Received wrong init req cnt:%d, max_delay:%d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).init_pending_req_cnt, (*(ctx_isp)).max_delay, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                    break '__lbl_put_ref;
                                }
                            }
                            if ((((((*(ctx_isp)).vfps_aux_context) as i32)) != 0) && ((((*(req)).request_id) > ((0 as u64))))) {
                                (*(ctx_isp)).resume_hw_in_flushed = ((1 as i32)) != 0;
                            } else {
                                (*(ctx_isp)).resume_hw_in_flushed = ((0 as i32)) != 0;
                            }
                            if (((*(ctx)).state) == ((((4 as i32)) as u32))) {
                                { let __lp = ((&raw mut (*(ctx_isp)).num_inits_post_flush)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                        } else {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7865 as i32), ((b"Received INIT pkt in wrong state:%d, ctx:%u, link:0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                    } else {
                        if (((*(ctx)).state) < ((((3 as i32)) as u32))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7872 as i32), ((b"Received update req %lld in wrong state:%d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                            break '__lbl_put_ref;
                        }
                        if (((((*(ctx)).state) == ((((4 as i32)) as u32)))) && ((((*(ctx_isp)).num_inits_post_flush) < ((((2 as i32)) as u32))))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7882 as i32), ((b"Received update req %lld in wrong state:%d, ctx_idx: %u, link: 0x%x, still waiting on INITs to resume num_inits: %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).num_inits_post_flush);
 };
                            break '__lbl_put_ref;
                        }
                        if ((((((*(ctx_isp)).offline_context) as i32)) != 0) || (((((*(ctx_isp)).vfps_aux_context) as i32)) != 0)) {
                            __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((1 as i32)) != 0);
                        } else {
                            if ((*((*(ctx)).ctx_crm_intf)).add_req).is_some() {
                                memset((((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                                (add_req).link_hdl = (*(ctx)).link_hdl;
                                (add_req).dev_hdl = (*(ctx)).dev_hdl;
                                (add_req).req_id = (*(req)).request_id;
                                (add_req).trigger_skip = ((*(req_isp)).hw_update_data).mup_en;
                                rc = (((*((*(ctx)).ctx_crm_intf)).add_req).unwrap_unchecked())((((&raw mut (add_req))) as *mut cam_req_mgr_add_request));
                                if (rc) != 0 {
                                    if ((rc) == (((53 as i32)).wrapping_neg())) {
                                        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7899 as i32), ((b"Add req failed: req id=%llu, it has been flushed on link 0x%x ctx %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).link_hdl, (*(ctx)).ctx_id);
 };
                                    } else {
                                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7903 as i32), ((b"Add req failed: req id=%llu on link 0x%x ctx %u\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).link_hdl, (*(ctx)).ctx_id);
 };
                                    }
                                } else {
                                    __cam_isp_ctx_enqueue_request_in_order(ctx, req, ((1 as i32)) != 0);
                                    cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), (((((&raw mut (add_req))) as *mut cam_req_mgr_add_request)) as *mut core::ffi::c_void), ((((1 as i32)).wrapping_neg()) as u64), ((1 as i32)).wrapping_neg(), (3 as i32));
                                }
                            } else {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7912 as i32), ((b"Unable to add request: req id=%llu,ctx: %u,link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                                rc = ((19 as i32)).wrapping_neg();
                            }
                        }
                    }
                    if (rc) != 0 {
                        break '__lbl_put_ref;
                    }
                    if ((isp_ctx_debug).enable_cdm_cmd_buff_dump) != 0 {
                        cam_isp_ctx_dump_req(req_isp, (0 as u64), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), ((0 as i32)) != 0);
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7924 as i32), ((b"Preprocessing Config req_id %lld successful on ctx %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    if ((((((*(ctx_isp)).offline_context) as i32)) != 0) && ((atomic_read((((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                        __cam_isp_ctx_schedule_apply_req(ctx_isp);
                    } else {
                        if ((((((*(ctx_isp)).vfps_aux_context) as i32)) != 0) && (((((*(req_isp)).hw_update_data).packet_opcode_type) != ((((1 as i32)) as u32))))) {
                            __cam_isp_ctx_apply_pending_req(((ctx_isp) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                    return rc;
                } // label: put_ref
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        if (cam_sync_put_obj_ref(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id)) != 0 {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7938 as i32), ((b"Failed to put ref of fence %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                        if ((((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32)))) && ((cam_sync_put_obj_ref(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id)) != 0)) {
                            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_top_state\0".as_ptr()) as *const u8), (7945 as i32), ((b"Failed to put ref of early fence %d, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        }
                    }
                }
            } // label: free_req_and_buf_tracker_list
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            kmd_buff = (((&raw mut ((*(req_isp)).hw_update_data).kmd_cmd_buff_info)) as *mut cam_kmd_buf_info);
            cam_mem_put_kref((*(kmd_buff)).handle);
        } // label: free_packet
        cam_common_mem_free(((packet) as *mut core::ffi::c_void));
    } // label: free_req
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).free_req_list)) as *mut list_head));
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 7963
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_allocate_mem_fcg_config(mut fcg_caps: *mut cam_isp_fcg_caps, mut req_isp: *mut cam_isp_ctx_req, mut sfe_en: bool) -> i32 {
    let mut fcg_info: *mut cam_isp_fcg_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_config_info);
    let mut fcg_ch_ctx_internal: *mut cam_isp_ch_ctx_fcg_config_internal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ch_ctx_fcg_config_internal);
    let mut max_fcg_ch_ctx: u32 = 0 as u32;
    let mut max_fcg_predictions: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    fcg_info = (((&raw mut ((*(req_isp)).hw_update_data).fcg_info)) as *mut cam_isp_fcg_config_info);
    if (*(fcg_caps)).ife_fcg_supported {
        max_fcg_ch_ctx = (*(fcg_caps)).max_ife_fcg_ch_ctx;
        max_fcg_predictions = (*(fcg_caps)).max_ife_fcg_predictions;
        ((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_fcg_config\0".as_ptr()) as *const u8), (7982 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((max_fcg_ch_ctx) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((max_fcg_ch_ctx) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_isp_ch_ctx_fcg_config_internal);
        if (!(!(((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        fcg_ch_ctx_internal = ((*(fcg_info)).ife_fcg_config).ch_ctx_fcg_configs;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (max_fcg_ch_ctx))) { break '__kf_loop_1; }
                ((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_fcg_config\0".as_ptr()) as *const u8), (7991 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((max_fcg_predictions) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((max_fcg_predictions) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_isp_predict_fcg_config_internal);
                if (!(!(((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
            }
        }
    }
    if ((((((*(fcg_caps)).sfe_fcg_supported) as i32)) != 0) && ((((sfe_en) as i32)) != 0)) {
        max_fcg_ch_ctx = (*(fcg_caps)).max_sfe_fcg_ch_ctx;
        max_fcg_predictions = (*(fcg_caps)).max_sfe_fcg_predictions;
        ((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_fcg_config\0".as_ptr()) as *const u8), (8004 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((max_fcg_ch_ctx) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((max_fcg_ch_ctx) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((max_fcg_ch_ctx) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_isp_ch_ctx_fcg_config_internal);
        if (!(!(((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        fcg_ch_ctx_internal = ((*(fcg_info)).sfe_fcg_config).ch_ctx_fcg_configs;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (max_fcg_ch_ctx))) { break '__kf_loop_2; }
                ((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_fcg_config\0".as_ptr()) as *const u8), (8013 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((max_fcg_predictions) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((max_fcg_predictions) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((max_fcg_predictions) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_isp_predict_fcg_config_internal);
                if (!(!(((*(fcg_ch_ctx_internal).wrapping_offset((i) as isize))).predicted_fcg_configs).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 8022
unsafe extern "C" fn __cam_isp_ctx_allocate_mem_hw_entries(mut ctx: *mut cam_context, mut param: *mut cam_hw_acquire_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut max_res: u32 = 0 as u32;
    let mut max_hw_upd_entries: u32 = 0 as u32;
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut temp_req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut fcg_caps: *mut cam_isp_fcg_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_caps);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__23: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__24: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__25: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__26: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        max_res = (0 as u32);
        max_hw_upd_entries = (((30 as i32)) as u32);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        if (!(((*((((&raw mut ((*(param)).op_params).param_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
            max_res = (((24 as i32)) as u32);
        } else {
            max_res = (*((((&raw mut ((*(param)).op_params).param_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            if ((((((*(param)).op_flags) as u64)) & ((16 as u64)))) != 0 {
                { let __old = max_res; let __nv = __old.wrapping_add((*((((&raw mut ((*(param)).op_params).param_list)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))); max_res = __nv; __nv };
                max_hw_upd_entries = (((40 as i32)) as u32);
            }
        }
        (*(ctx)).max_in_map_entries = max_res;
        (*(ctx)).max_out_map_entries = max_res;
        (*(ctx)).max_hw_update_entries = max_hw_upd_entries;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8052 as i32), ((b"Allocate max_entries: 0x%x max_res: 0x%x is_sfe_en: %d, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), max_hw_upd_entries, max_res, (((((*(param)).op_flags) as u64)) & ((16 as u64))), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        (*(ctx)).hw_update_entry = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64 as u64), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8056 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut *mut cam_hw_update_entry);
        if (!(!((*(ctx)).hw_update_entry).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8060 as i32), ((b"%s[%u] no memory, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(ctx)).in_map_entries = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64 as u64), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8066 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut *mut cam_hw_fence_map_entry);
        if (!(!((*(ctx)).in_map_entries).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8070 as i32), ((b"%s[%u] no memory for in_map_entries, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(ctx)).out_map_entries = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64 as u64), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8077 as i32)) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__7 = __kvmalloc_node_noprof((64 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__7 } } }) } else { { { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kvmalloc_array_node_noprof((((8 as i32)) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } } })) as *mut *mut cam_hw_fence_map_entry);
        if (!(!((*(ctx)).out_map_entries).is_null())) {
            { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8081 as i32), ((b"%s[%u] no memory for out_map_entries, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8090 as i32)) } else { { { let mut _res__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__12: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__11 = __kvmalloc_node_noprof((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__11 = __kvmalloc_node_noprof((((((*(ctx)).max_hw_update_entries) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__11 } } }) } else { { { let mut _res__13: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__14: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__13 = _kvmalloc_array_node_noprof((((*(ctx)).max_hw_update_entries) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__13 = _kvmalloc_array_node_noprof((((*(ctx)).max_hw_update_entries) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__13 } } })) as *mut cam_hw_update_entry);
                if (!(!((*((*(ctx)).hw_update_entry).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8093 as i32), ((b"%s[%u] no memory for hw_update_entry: %u, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i, (*(ctx)).link_hdl);
 };
                    return ((12 as i32)).wrapping_neg();
                }
                (*((*(ctx)).in_map_entries).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8099 as i32)) } else { { { let mut _res__15: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__16: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__15 = __kvmalloc_node_noprof((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__15 = __kvmalloc_node_noprof((((((*(ctx)).max_in_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__15 } } }) } else { { { let mut _res__17: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__18: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__17 = _kvmalloc_array_node_noprof((((*(ctx)).max_in_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__17 = _kvmalloc_array_node_noprof((((*(ctx)).max_in_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__17 } } })) as *mut cam_hw_fence_map_entry);
                if (!(!((*((*(ctx)).in_map_entries).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8103 as i32), ((b"%s[%u] no memory for in_map_entries: %u, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i, (*(ctx)).link_hdl);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*((*(ctx)).out_map_entries).wrapping_offset((i) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8110 as i32)) } else { { { let mut _res__19: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__20: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__19 = __kvmalloc_node_noprof((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__19 = __kvmalloc_node_noprof((((((*(ctx)).max_out_map_entries) as u64)).wrapping_mul((48u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__19 } } }) } else { { { let mut _res__21: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__22: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__21 = _kvmalloc_array_node_noprof((((*(ctx)).max_out_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__21 = _kvmalloc_array_node_noprof((((*(ctx)).max_out_map_entries) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__21 } } })) as *mut cam_hw_fence_map_entry);
                if (!(!((*((*(ctx)).out_map_entries).wrapping_offset((i) as isize))).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8114 as i32), ((b"%s[%u] no memory for out_map_entries: %u, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, i, (*(ctx)).link_hdl);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                ((*((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).deferred_fence_map_index = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(param)).total_ports_acq) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8121 as i32)) } else { { { let mut _res__23: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__24: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__23 = __kvmalloc_node_noprof((((((*(param)).total_ports_acq) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__23 = __kvmalloc_node_noprof((((((*(param)).total_ports_acq) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__23 } } }) } else { { { let mut _res__25: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__26: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__25 = _kvmalloc_array_node_noprof((((*(param)).total_ports_acq) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__25 = _kvmalloc_array_node_noprof((((*(param)).total_ports_acq) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__25 } } })) as *mut u32);
                if (!(!(((*((((&raw mut (*(ctx_isp)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).deferred_fence_map_index).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8124 as i32), ((b"%s[%d] no memory for defer fence map idx arr, ports:%u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(param)).total_ports_acq);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
        fcg_caps = ((*(ctx_isp)).fcg_tracker).fcg_caps;
        {
            { { let __v: *mut cam_ctx_request = { {
}
((((((((*((((&raw mut (*(ctx)).free_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_ctx_request = temp_req; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(temp_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; temp_req = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).free_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
                (*(req_isp)).cfg = (*((*(ctx)).hw_update_entry).wrapping_offset(((*(req)).index) as isize));
                (*(req_isp)).fence_map_in = (*((*(ctx)).in_map_entries).wrapping_offset(((*(req)).index) as isize));
                (*(req_isp)).fence_map_out = (*((*(ctx)).out_map_entries).wrapping_offset(((*(req)).index) as isize));
                if (((!(!(fcg_caps).is_null()))) || ((((!((*(fcg_caps)).ife_fcg_supported))) && ((!((*(fcg_caps)).sfe_fcg_supported)))))) {
                    continue '__kf_loop_2;
                }
                rc = __cam_isp_ctx_allocate_mem_fcg_config(fcg_caps, req_isp, ((((((*(param)).op_flags) as u64)) & ((16 as u64)))) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8151 as i32), ((b"No sufficient memory for FCG channel/context in %s, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
        if !(fcg_caps).is_null() {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_allocate_mem_hw_entries\0".as_ptr()) as *const u8), (8162 as i32), ((b"Finish allocating FCG related structure, ctx_id: %u, FCG IFE/MC_TFE supported: %d, FCG SFE supported: %d, SFE_EN: %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (((*(fcg_caps)).ife_fcg_supported) as i32), (((*(fcg_caps)).sfe_fcg_supported) as i32), ((((((((*(param)).op_flags) as u64)) & ((16 as u64)))) != 0) as i32));
 };
}
 };
        }
        return rc;
    } // label: end
    __cam_isp_ctx_free_mem_hw_entries(ctx);
    return rc;
    0 as i32
}

// source line 8172
unsafe extern "C" fn __cam_isp_ctx_acquire_dev_in_available(mut ctx: *mut cam_context, mut cmd: *mut cam_acquire_dev_cmd_unified) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut param: cam_hw_acquire_args = core::mem::zeroed::<cam_hw_acquire_args>();
    let mut isp_res: *mut cam_isp_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource);
    let mut req_hdl_param: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut release: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_res: {
            '__lbl_free_hw: {
                '__lbl_get_dev_handle: {
                    rc = (0 as i32);
                    isp_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource);
                    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                    if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8188 as i32), ((b"HW interface is not ready, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8196 as i32), ((b"session_hdl 0x%x, num_resources %d, hdl type %d, res %lld, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).session_handle, (*(cmd)).num_resources, (*(cmd)).handle_type, (*(cmd)).resource_hdl, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(ctx_isp)).v4l2_event_sub_ids = cam_req_mgr_get_id_subscribed();
                    if (((*(cmd)).num_resources) == ((4278124286 as u32))) {
                        (*(ctx_isp)).split_acquire = ((1 as i32)) != 0;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8203 as i32), ((b"Acquire dev handle, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        break '__lbl_get_dev_handle;
                    }
                    if (((*(cmd)).num_resources) > ((((24 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8209 as i32), ((b"Too much resources in the acquire, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8217 as i32), ((b"Only user pointer is supported, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    isp_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((24u64)).wrapping_mul((((*(cmd)).num_resources) as u64))), (3264 as u32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8223 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((24u64)).wrapping_mul((((*(cmd)).num_resources) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((24u64)).wrapping_mul((((*(cmd)).num_resources) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_resource);
                    if (!(!(isp_res).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8230 as i32), ((b"start copy %d resources from user, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).num_resources, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    if (copy_from_user(((isp_res) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).resource_hdl) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((24u64)).wrapping_mul((((*(cmd)).num_resources) as u64))))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_free_res;
                    }
                    memset((((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void), (0 as i32), (200u64));
                    (param).context_data = ((ctx) as *mut core::ffi::c_void);
                    (param).event_cb = (*(ctx)).irq_cb_intf;
                    (param).sec_pf_evt_cb = Some(cam_context_dump_pf_info);
                    (param).num_acq = (*(cmd)).num_resources;
                    (param).acquire_info = ((isp_res) as u64);
                    rc = __cam_isp_ctx_allocate_mem_hw_entries(ctx, (((&raw mut (param))) as *mut cam_hw_acquire_args));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8248 as i32), ((b"Ctx[%u] link: 0x%x allocate hw entry fail\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        break '__lbl_free_res;
                    }
                    rc = (((*((*(ctx)).hw_mgr_intf)).hw_acquire).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void));
                    if ((rc) != ((0 as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8257 as i32), ((b"Acquire device failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        break '__lbl_free_res;
                    }
                    (hw_cmd_args).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                    (hw_cmd_args).cmd_type = (0 as u32);
                    (isp_hw_cmd_args).cmd_type = (((4 as i32)) as u32);
                    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8270 as i32), ((b"HW command failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                        break '__lbl_free_hw;
                    }
                    if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((2 as i32)) as u64))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8280 as i32), ((b"RDI only session Context, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                        (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine))) as *mut cam_ctx_ops);
                        (*(ctx_isp)).rdi_only_context = ((1 as i32)) != 0;
                    } else {
                        if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((1 as i32)) as u64))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8289 as i32), ((b"FS2 Session has PIX, RD and RDI, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_fs2_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_fs2_state_machine))) as *mut cam_ctx_ops);
                        } else {
                            if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((4 as i32)) as u64))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8297 as i32), ((b"offline Session has PIX and RD resources, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_offline_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            } else {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8303 as i32), ((b"Session has PIX or PIX and RDI resources, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                                (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                                (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_activated_state_machine))) as *mut cam_ctx_ops);
                            }
                        }
                    }
                    (*(ctx_isp)).hw_ctx = (param).ctxt_to_hw_map;
                    (*(ctx_isp)).hw_acquired = ((1 as i32)) != 0;
                    (*(ctx_isp)).split_acquire = ((0 as i32)) != 0;
                    (*(ctx)).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                    (*(ctx_isp)).bubble_recover_dis = (((isp_hw_cmd_args).u).ctx_info).bubble_recover_dis;
                    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                            atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                        }
                    }
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8322 as i32), ((b"Ctx_type: %u, ctx_id: %u, hw_mgr_ctx: %u bubble_recover %d\0".as_ptr()) as *const u8), (((isp_hw_cmd_args).u).ctx_info).r#type, (*(ctx)).ctx_id, (param).hw_mgr_ctx_id, (((((isp_hw_cmd_args).u).ctx_info).bubble_recover_dis) as i32));
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((isp_res) as *const core::ffi::c_void)); } } else { { kvfree(((isp_res) as *const core::ffi::c_void)); } });
                    isp_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource);
                } // label: get_dev_handle
                (req_hdl_param).session_hdl = (*(cmd)).session_handle;
                (req_hdl_param).v4l2_sub_dev_flag = (0 as i32);
                (req_hdl_param).media_entity_flag = (0 as i32);
                (req_hdl_param).ops = (((*(ctx)).crm_ctx_intf) as *mut core::ffi::c_void);
                (req_hdl_param).r#priv = ((ctx) as *mut core::ffi::c_void);
                (req_hdl_param).dev_id = (((3 as i32)) as u64);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8336 as i32), ((b"get device handle form bridge, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                (*(ctx)).dev_hdl = cam_create_device_hdl((((&raw mut (req_hdl_param))) as *mut cam_create_dev_hdl));
                if (((*(ctx)).dev_hdl) <= ((0 as i32))) {
                    rc = ((14 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8341 as i32), ((b"Can not create device handle, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_hw;
                }
                (*(cmd)).dev_handle = (*(ctx)).dev_hdl;
                (*(ctx)).session_hdl = (*(cmd)).session_handle;
                (*(ctx)).state = (((2 as i32)) as u32);
                trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_acquire_dev_in_available\0".as_ptr()) as *const u8), (8353 as i32), ((b"Acquire success: session_hdl 0x%x num_rsrces %d ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).session_handle, (*(cmd)).num_resources, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                return rc;
            } // label: free_hw
            (release).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            if (*(ctx_isp)).hw_acquired {
                (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (release))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
            }
            (*(ctx_isp)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(ctx_isp)).hw_acquired = ((0 as i32)) != 0;
        } // label: free_res
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((isp_res) as *const core::ffi::c_void)); } } else { { kvfree(((isp_res) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 8370
unsafe extern "C" fn __cam_isp_ctx_acquire_hw_v1(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd: *mut cam_acquire_hw_cmd_v1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_acquire_hw_cmd_v1);
    let mut param: cam_hw_acquire_args = core::mem::zeroed::<cam_hw_acquire_args>();
    let mut release: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut acquire_hw_info: *mut cam_isp_acquire_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_acquire_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_res: {
            '__lbl_free_hw: {
                rc = (0 as i32);
                cmd = ((args) as *mut cam_acquire_hw_cmd_v1);
                ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                acquire_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_acquire_hw_info);
                if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8387 as i32), ((b"HW interface is not ready, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8395 as i32), ((b"session_hdl 0x%x, hdl type %d, res %lld ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).session_handle, (*(cmd)).handle_type, (*(cmd)).resource_hdl, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8400 as i32), ((b"Only user pointer is supported, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((*(cmd)).data_size) as u64)) < ((32u64))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8407 as i32), ((b"data_size is not a valid value, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_end;
                }
                acquire_hw_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((*(cmd)).data_size) as u64), (3264 as u32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8411 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((*(cmd)).data_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((*(cmd)).data_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_acquire_hw_info);
                if (!(!(acquire_hw_info).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8418 as i32), ((b"start copy resources from user, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (copy_from_user(((acquire_hw_info) as *mut core::ffi::c_void), (((((*(cmd)).resource_hdl) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((*(cmd)).data_size) as u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_free_res;
                }
                memset((((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void), (0 as i32), (200u64));
                (param).context_data = ((ctx) as *mut core::ffi::c_void);
                (param).event_cb = (*(ctx)).irq_cb_intf;
                (param).sec_pf_evt_cb = Some(cam_context_dump_pf_info);
                (param).num_acq = (4278124286 as u32);
                (param).acquire_info_size = (*(cmd)).data_size;
                (param).acquire_info = ((acquire_hw_info) as u64);
                (param).mini_dump_cb = Some(__cam_isp_ctx_minidump_cb);
                rc = __cam_isp_ctx_allocate_mem_hw_entries(ctx, (((&raw mut (param))) as *mut cam_hw_acquire_args));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8439 as i32), ((b"Ctx[%u] link: 0x%x allocate hw entry fail\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_res;
                }
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_acquire).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void));
                if ((rc) != ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8448 as i32), ((b"Acquire device failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_res;
                }
                (*(ctx_isp)).support_consumed_addr = ((((((param).op_flags) as u64)) & ((4 as u64)))) != 0;
                (hw_cmd_args).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((4 as i32)) as u32);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8464 as i32), ((b"HW command failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_hw;
                }
                if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((2 as i32)) as u64))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8474 as i32), ((b"RDI only session Context, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                    (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine))) as *mut cam_ctx_ops);
                    (*(ctx_isp)).rdi_only_context = ((1 as i32)) != 0;
                } else {
                    if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((1 as i32)) as u64))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8483 as i32), ((b"FS2 Session has PIX, RD and RDI, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_fs2_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                        (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_fs2_state_machine))) as *mut cam_ctx_ops);
                    } else {
                        if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((4 as i32)) as u64))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8490 as i32), ((b"Offline session has PIX and RD resources, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_offline_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            (*(ctx_isp)).substate_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_ops);
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8496 as i32), ((b"Session has PIX or PIX and RDI resources, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_activated_state_machine))) as *mut cam_ctx_ops);
                        }
                    }
                }
                (*(ctx_isp)).hw_ctx = (param).ctxt_to_hw_map;
                (*(ctx_isp)).hw_acquired = ((1 as i32)) != 0;
                (*(ctx)).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                        atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                    }
                }
                trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_acquire_hw_v1\0".as_ptr()) as *const u8), (8517 as i32), ((b"Acquire success:session_hdl 0x%xs ctx_type %d ctx %u link: 0x%x hw_mgr_ctx: %u\0".as_ptr()) as *const u8), (*(ctx)).session_hdl, (((isp_hw_cmd_args).u).ctx_info).r#type, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (param).hw_mgr_ctx_id);
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_hw_info) as *const core::ffi::c_void)); } });
                return rc;
            } // label: free_hw
            (release).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (release))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
            (*(ctx_isp)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(ctx_isp)).hw_acquired = ((0 as i32)) != 0;
        } // label: free_res
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_hw_info) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 8532
unsafe extern "C" fn cam_req_mgr_process_workq_apply_req_worker(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 8537
#[inline(always)]
unsafe extern "C" fn __cam_isp_ctx_convert_hw_id_to_string(mut ife_hw_name: *mut u8, mut buf_size: u64, mut hw_idx: u32) {
    let mut num_hw: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut tmp_buf: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    if (((hw_idx) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE0 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE1 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE2 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE0_LITE \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE1_LITE \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE2_LITE \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE3_LITE \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"IFE4_LITE \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((4096 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"SFE0 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((8192 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"SFE1 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if (((hw_idx) & ((((16384 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(snprintf((ife_hw_name).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(((len) as u64))), ((b"SFE2 \0".as_ptr()) as *const u8))); len = __nv; __nv };
        { let __old = num_hw; let __nv = (__old).wrapping_add(1); num_hw = __nv; __old };
    }
    if ((((num_hw) <= ((0 as i32)))) || (((num_hw) > ((2 as i32))))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_convert_hw_id_to_string\0".as_ptr()) as *const u8), (8610 as i32), ((b"Wrong hw id, hw id: 0x%x, num_hw: %d\0".as_ptr()) as *const u8), hw_idx, num_hw);
 };
        return;
    }
    if ((num_hw) == ((2 as i32))) {
        snprintf((((&raw mut (tmp_buf))) as *mut u8), (30u64), ((b"Dual: %s\0".as_ptr()) as *const u8), ife_hw_name);
        len = snprintf(ife_hw_name, buf_size, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (tmp_buf))) as *mut u8));
    }
    if ((((len) > ((0 as i32)))) && (((((len) as u64)) < (buf_size)))) {
        (*(ife_hw_name).wrapping_offset((((len).wrapping_sub((1 as i32)))) as isize)) = (0 as u8);
    }
}

// source line 8624
unsafe extern "C" fn __cam_isp_ctx_acquire_hw_v2(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cmd: *mut cam_acquire_hw_cmd_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_acquire_hw_cmd_v2);
    let mut param: cam_hw_acquire_args = core::mem::zeroed::<cam_hw_acquire_args>();
    let mut release: cam_hw_release_args = core::mem::zeroed::<cam_hw_release_args>();
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut acquire_hw_info: *mut cam_isp_acquire_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_acquire_hw_info);
    let mut query_cmd: cam_isp_comp_record_query = core::mem::zeroed::<cam_isp_comp_record_query>();
    let mut msg: cam_req_mgr_notify_msg = core::mem::zeroed::<cam_req_mgr_notify_msg>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_res: {
            '__lbl_free_hw: {
                rc = (0 as i32);
                cmd = ((args) as *mut cam_acquire_hw_cmd_v2);
                ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
                acquire_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_acquire_hw_info);
                msg = { let mut __init: cam_req_mgr_notify_msg = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
                if (!(!((*(ctx)).hw_mgr_intf).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8642 as i32), ((b"HW interface is not ready, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8650 as i32), ((b"session_hdl 0x%x, hdl type %d, res %lld, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(cmd)).session_handle, (*(cmd)).handle_type, (*(cmd)).resource_hdl, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8655 as i32), ((b"Only user pointer is supported, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((*(cmd)).data_size) as u64)) < ((32u64))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8662 as i32), ((b"data_size is not a valid value, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_end;
                }
                acquire_hw_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((*(cmd)).data_size) as u64), (3264 as u32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8666 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((*(cmd)).data_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((*(cmd)).data_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_acquire_hw_info);
                if (!(!(acquire_hw_info).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8673 as i32), ((b"start copy resources from user, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                if (copy_from_user(((acquire_hw_info) as *mut core::ffi::c_void), (((((*(cmd)).resource_hdl) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((*(cmd)).data_size) as u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_free_res;
                }
                memset((((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void), (0 as i32), (200u64));
                (param).context_data = ((ctx) as *mut core::ffi::c_void);
                (param).event_cb = (*(ctx)).irq_cb_intf;
                (param).sec_pf_evt_cb = Some(cam_context_dump_pf_info);
                (param).num_acq = (4278124286 as u32);
                (param).acquire_info_size = (*(cmd)).data_size;
                (param).acquire_info = ((acquire_hw_info) as u64);
                (param).mini_dump_cb = Some(__cam_isp_ctx_minidump_cb);
                (param).ctx_id = (*(ctx)).ctx_id;
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_acquire).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (param))) as *mut cam_hw_acquire_args)) as *mut core::ffi::c_void));
                if ((rc) != ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8696 as i32), ((b"Acquire device failed, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_res;
                }
                ((*(ctx_isp)).fcg_tracker).fcg_caps = ((((param).op_params).fcg_caps) as *mut cam_isp_fcg_caps);
                if (!(!(((*(ctx_isp)).fcg_tracker).fcg_caps).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8704 as i32), ((b"Failed in getting FCG caps, ctx_id: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_free_res;
                }
                rc = __cam_isp_ctx_allocate_mem_hw_entries(ctx, (((&raw mut (param))) as *mut cam_hw_acquire_args));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8712 as i32), ((b"Ctx[%u] link: 0x%x allocate hw entry fail\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_hw;
                }
                (*(ctx_isp)).custom_enabled = ((((((param).op_flags) as u64)) & ((1 as u64)))) != 0;
                (*(ctx_isp)).use_frame_header_ts = ((((((param).op_flags) as u64)) & ((2 as u64)))) != 0;
                (*(ctx_isp)).use_default_apply = ((((((param).op_flags) as u64)) & ((8 as u64)))) != 0;
                (*(ctx_isp)).support_consumed_addr = ((((((param).op_flags) as u64)) & ((4 as u64)))) != 0;
                (*(ctx_isp)).aeb_enabled = ((((((param).op_flags) as u64)) & ((32 as u64)))) != 0;
                (*(ctx_isp)).mode_switch_en = ((((((param).op_flags) as u64)) & ((64 as u64)))) != 0;
                (*(ctx_isp)).sfe_en = ((((((param).op_flags) as u64)) & ((16 as u64)))) != 0;
                (*(ctx_isp)).vfe_bus_comp_grp = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((5256 as u64), (3264 as u32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8737 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((5256 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((5256 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } }) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kvmalloc_array_node_noprof((((18 as i32)) as u64), (292u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kvmalloc_array_node_noprof((((18 as i32)) as u64), (292u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } } })) as *mut cam_isp_context_comp_record);
                if (!(!((*(ctx_isp)).vfe_bus_comp_grp).is_null())) {
                    { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8740 as i32), ((b"%s[%d] no memory for vfe_bus_comp_grp\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if ((((((param).op_flags) as u64)) & ((16 as u64)))) != 0 {
                    (*(ctx_isp)).sfe_bus_comp_grp = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3504 as u64), (3264 as u32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8747 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((3504 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((3504 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } }) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof((((12 as i32)) as u64), (292u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof((((12 as i32)) as u64), (292u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } } })) as *mut cam_isp_context_comp_record);
                    if (!(!((*(ctx_isp)).sfe_bus_comp_grp).is_null())) {
                        { cam_print_log((3 as i32), (19 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8750 as i32), ((b"%s[%d] no memory for sfe_bus_comp_grp\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
                (query_cmd).vfe_bus_comp_grp = (*(ctx_isp)).vfe_bus_comp_grp;
                if !((*(ctx_isp)).sfe_bus_comp_grp).is_null() {
                    (query_cmd).sfe_bus_comp_grp = (*(ctx_isp)).sfe_bus_comp_grp;
                }
                (hw_cmd_args).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((10 as i32)) as u32);
                (isp_hw_cmd_args).cmd_data = (((((&raw mut (query_cmd))) as *mut cam_isp_comp_record_query)) as *mut core::ffi::c_void);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8767 as i32), ((b"HW command failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_free_hw;
                }
                (hw_cmd_args).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((4 as i32)) as u32);
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8780 as i32), ((b"HW command failed, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    break '__lbl_free_hw;
                }
                if ((param).valid_acquired_hw) != 0 {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                            (*((((&raw mut ((*(cmd)).hw_info).acquired_hw_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (param).acquired_hw_id)) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                            {
                                j = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < ((3 as i32)))) { break '__kf_loop_3; }
                                    (*((((((((&raw mut ((*(cmd)).hw_info).acquired_hw_path)) as *mut [u32; 3])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (param).acquired_hw_path)) as *mut [u32; 3])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize));
                                }
                            }
                        }
                    }
                    (*(ctx_isp)).hw_idx = (*((((&raw mut (param).acquired_hw_id)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                }
                if ((!((*(ctx)).ctx_crm_intf).is_null()) && (((*((*(ctx)).ctx_crm_intf)).notify_msg).is_some())) {
                    (msg).link_hdl = (*(ctx)).link_hdl;
                    (msg).dev_hdl = (*(ctx)).dev_hdl;
                    (msg).msg_type = (((1 as i32)) as u32);
                    __cam_isp_ctx_convert_hw_id_to_string((((((((&raw mut ((msg).u).ife_hw_name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (30u64), (*(ctx_isp)).hw_idx);
                    rc = (((*((*(ctx)).ctx_crm_intf)).notify_msg).unwrap_unchecked())((((&raw mut (msg))) as *mut cam_req_mgr_notify_msg));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8806 as i32), ((b"Failed at updating IFE hw idx to CRM\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                }
                ((*(cmd)).hw_info).valid_acquired_hw = (param).valid_acquired_hw;
                ((*(cmd)).hw_info).valid_acquired_hw = (param).valid_acquired_hw;
                if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((2 as i32)) as u64))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8822 as i32), ((b"RDI only session Context, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                    (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                    (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_rdi_only_activated_state_machine))) as *mut cam_ctx_ops);
                    (*(ctx_isp)).rdi_only_context = ((1 as i32)) != 0;
                } else {
                    if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((1 as i32)) as u64))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8831 as i32), ((b"FS2 Session has PIX, RD and RDI, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                        (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_fs2_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                        (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_fs2_state_machine))) as *mut cam_ctx_ops);
                    } else {
                        if (((((isp_hw_cmd_args).u).ctx_info).r#type) == ((((4 as i32)) as u64))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8838 as i32), ((b"Offline Session has PIX and RD resources, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_offline_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            (*(ctx_isp)).substate_machine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_ops);
                            (*(ctx_isp)).offline_context = ((1 as i32)) != 0;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8845 as i32), ((b"Session has PIX or PIX and RDI resources, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                            (*(ctx_isp)).substate_machine_irq = (((&raw mut (cam_isp_ctx_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
                            (*(ctx_isp)).substate_machine = (((&raw mut (cam_isp_ctx_activated_state_machine))) as *mut cam_ctx_ops);
                        }
                    }
                }
                if ((((((*(ctx_isp)).offline_context) as i32)) != 0) || (((((*(ctx_isp)).vfps_aux_context) as i32)) != 0)) {
                    rc = cam_req_mgr_workq_create(((b"ife_apply_req\0".as_ptr()) as *mut u8), (20 as i32), (((&raw mut (*(ctx_isp)).workq)) as *mut *mut cam_req_mgr_core_workq), (((1 as i32)) as u32), (0 as i32), Some(cam_req_mgr_process_workq_apply_req_worker));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8861 as i32), ((b"Failed to create workq for IFE rc:%d offline: %s vfps: %s ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), rc, (if ((((*(ctx_isp)).offline_context) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(ctx_isp)).vfps_aux_context) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                }
                (*(ctx_isp)).hw_ctx = (param).ctxt_to_hw_map;
                (*(ctx_isp)).hw_acquired = ((1 as i32)) != 0;
                (*(ctx)).ctxt_to_hw_map = (param).ctxt_to_hw_map;
                (*(ctx)).hw_mgr_ctx_id = (param).hw_mgr_ctx_id;
                (*(ctx_isp)).bubble_recover_dis = (((isp_hw_cmd_args).u).ctx_info).bubble_recover_dis;
                snprintf((((&raw mut (*(ctx)).ctx_id_string)) as *mut u8), (128u64), ((b"%s_ctx[%d]_hwmgrctx[%d]_hwidx[0x%x]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).dev_name)) as *mut u8), (*(ctx)).ctx_id, (*(ctx)).hw_mgr_ctx_id, (*(ctx_isp)).hw_idx);
                trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_acquire_hw_v2\0".as_ptr()) as *const u8), (8881 as i32), ((b"Acquire success: session_hdl 0x%xs ctx_type %d ctx %u link: 0x%x hw_mgr_ctx: %u\0".as_ptr()) as *const u8), (*(ctx)).session_hdl, (((isp_hw_cmd_args).u).ctx_info).r#type, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (param).hw_mgr_ctx_id);
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_hw_info) as *const core::ffi::c_void)); } });
                return rc;
            } // label: free_hw
            (release).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
            (((*((*(ctx)).hw_mgr_intf)).hw_release).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (release))) as *mut cam_hw_release_args)) as *mut core::ffi::c_void));
            (*(ctx_isp)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(ctx_isp)).hw_acquired = ((0 as i32)) != 0;
        } // label: free_res
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_hw_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_hw_info) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 8896
unsafe extern "C" fn __cam_isp_ctx_acquire_hw_in_acquired(mut ctx: *mut cam_context, mut args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut api_version: u32 = 0 as u32;
    if (((!(!(ctx).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_in_acquired\0".as_ptr()) as *const u8), (8903 as i32), ((b"Invalid input pointer\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    api_version = (*(((args) as *mut u32)));
    if ((api_version) == ((((1 as i32)) as u32))) {
        rc = __cam_isp_ctx_acquire_hw_v1(ctx, args);
    } else {
        if ((api_version) == ((((2 as i32)) as u32))) {
            rc = __cam_isp_ctx_acquire_hw_v2(ctx, args);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_acquire_hw_in_acquired\0".as_ptr()) as *const u8), (8914 as i32), ((b"Unsupported api version %d, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), api_version, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    }
    return rc;
}

// source line 8919
unsafe extern "C" fn __cam_isp_ctx_config_dev_in_acquired(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    if (!((*(ctx_isp)).hw_acquired)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_acquired\0".as_ptr()) as *const u8), (8928 as i32), ((b"HW is not acquired, reject packet, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = __cam_isp_ctx_config_dev_in_top_state(ctx, cmd);
    if (((!((rc) != 0))) && ((((((*(ctx)).link_hdl) >= ((0 as i32)))) || (((((*(ctx_isp)).offline_context) as i32)) != 0)))) {
        (*(ctx)).state = (((3 as i32)) as u32);
        trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_acquired\0".as_ptr()) as *const u8), (8940 as i32), ((b"next state %d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 8944
unsafe extern "C" fn __cam_isp_ctx_issue_resume_util(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut start_cmd: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    if core::hint::unlikely((((*(ctx)).state) != ((((4 as i32)) as u32)))) {
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_issue_resume_util\0".as_ptr()) as *const u8), (8958 as i32), ((b"Cannot perform a resume if not in flushed state ctx: %u link: 0x%x state: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
    (hw_cmd_args).cmd_type = (0 as u32);
    (isp_hw_cmd_args).cmd_type = (((2 as i32)) as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_issue_resume_util\0".as_ptr()) as *const u8), (8971 as i32), ((b"Failed to resume HW rc: %d, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return rc;
    }
    (start_cmd).dev_handle = (*(ctx)).dev_hdl;
    (start_cmd).session_handle = (*(ctx)).session_hdl;
    rc = __cam_isp_ctx_start_dev_in_ready(ctx, (((&raw mut (start_cmd))) as *mut cam_start_stop_dev_cmd));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_issue_resume_util\0".as_ptr()) as *const u8), (8981 as i32), ((b"Failed to re-start HW after flush rc: %d, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    } else {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_issue_resume_util\0".as_ptr()) as *const u8), (8985 as i32), ((b"Received init after flush. Re-start HW complete in ctx:%d, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_issue_resume_util\0".as_ptr()) as *const u8), (8988 as i32), ((b"next state %d sub_state:%d ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx_isp)).substate_activated, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 8993
unsafe extern "C" fn __cam_isp_ctx_config_dev_in_flushed(mut ctx: *mut cam_context, mut cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut msg: cam_req_mgr_notify_msg = core::mem::zeroed::<cam_req_mgr_notify_msg>();
    '__lbl_end: {
        rc = (0 as i32);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        if (!((*(ctx_isp)).hw_acquired)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_flushed\0".as_ptr()) as *const u8), (9002 as i32), ((b"HW is not acquired, reject packet, ctx_id %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = __cam_isp_ctx_config_dev_in_top_state(ctx, cmd);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (!((*(ctx_isp)).init_received)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_config_dev_in_flushed\0".as_ptr()) as *const u8), (9014 as i32), ((b"Received update pckt in flushed state, skip start, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_flushed\0".as_ptr()) as *const u8), (9021 as i32), ((b"vfps_ctx:%s resume_hw_in_flushed:%d ctx:%u link: 0x%x\0".as_ptr()) as *const u8), (if ((((*(ctx_isp)).vfps_aux_context) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (((*(ctx_isp)).resume_hw_in_flushed) as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if (*(ctx_isp)).vfps_aux_context {
            if (!((*(ctx_isp)).resume_hw_in_flushed)) {
                break '__lbl_end;
            } else {
                (*(ctx_isp)).resume_hw_in_flushed = ((0 as i32)) != 0;
            }
        } else {
            if ((((((*(ctx_isp)).standby_en) as i32)) != 0) && ((((*(ctx_isp)).num_inits_post_flush) < ((((2 as i32)) as u32))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_config_dev_in_flushed\0".as_ptr()) as *const u8), (9034 as i32), ((b"Received %u number of INIT packets, expecting %u to resume on ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).num_inits_post_flush, (2 as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
                break '__lbl_end;
            }
        }
        if (*(ctx_isp)).standby_en {
            if ((!((*(ctx)).ctx_crm_intf).is_null()) && (((*((*(ctx)).ctx_crm_intf)).notify_msg).is_some())) {
                msg = { let mut __init: cam_req_mgr_notify_msg = core::mem::zeroed();
__init.link_hdl = (0 as i32);
__init };
                (msg).link_hdl = (*(ctx)).link_hdl;
                (msg).dev_hdl = (*(ctx)).dev_hdl;
                (msg).msg_type = (((2 as i32)) as u32);
                rc = (((*((*(ctx)).ctx_crm_intf)).notify_msg).unwrap_unchecked())((((&raw mut (msg))) as *mut cam_req_mgr_notify_msg));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_config_dev_in_flushed\0".as_ptr()) as *const u8), (9050 as i32), ((b"Failed at notifying for synced resume on ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                }
                return rc;
            }
        }
        rc = __cam_isp_ctx_issue_resume_util(ctx);
    } // label: end
    return rc;
    0 as i32
}

// source line 9062
unsafe extern "C" fn __cam_isp_ctx_link_in_acquired(mut ctx: *mut cam_context, mut link: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    if (!(!(link).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_link_in_acquired\0".as_ptr()) as *const u8), (9071 as i32), ((b"setup link info is null: %pK ctx: %u link: 0x%x\0".as_ptr()) as *const u8), link, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(link)).crm_cb).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_link_in_acquired\0".as_ptr()) as *const u8), (9077 as i32), ((b"crm cb is null: %pK ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(link)).crm_cb, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_link_in_acquired\0".as_ptr()) as *const u8), (9081 as i32), ((b"Enter.........ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    (*(ctx)).link_hdl = (*(link)).link_hdl;
    (*(ctx)).ctx_crm_intf = (*(link)).crm_cb;
    (*(ctx_isp)).subscribe_event = (((3 as i32)) as u32);
    (*(ctx_isp)).trigger_id = (*(link)).trigger_id;
    (*(ctx_isp)).mswitch_default_apply_delay_max_cnt = (0 as i32);
    atomic_set((((&raw mut (*(ctx_isp)).mswitch_default_apply_delay_ref_cnt)) as *mut atomic_t), (0 as i32));
    (*(ctx_isp)).max_delay = (*(link)).max_delay;
    if (((((*(link)).mode_switch_max_delay).wrapping_sub((((1 as i32)) as u32)))) > ((0 as u32))) {
        (*(ctx_isp)).handle_mswitch = ((1 as i32)) != 0;
        (*(ctx_isp)).mswitch_default_apply_delay_max_cnt = (((((*(link)).mode_switch_max_delay).wrapping_sub((((1 as i32)) as u32)))) as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_link_in_acquired\0".as_ptr()) as *const u8), (9098 as i32), ((b"Enabled mode switch handling on ctx: %u max delay cnt: %u\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx_isp)).mswitch_default_apply_delay_max_cnt);
 };
}
 };
        atomic_set((((&raw mut (*(ctx_isp)).mswitch_default_apply_delay_ref_cnt)) as *mut atomic_t), (*(ctx_isp)).mswitch_default_apply_delay_max_cnt);
    }
    if (*(ctx_isp)).init_received {
        (*(ctx)).state = (((3 as i32)) as u32);
        trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_link_in_acquired\0".as_ptr()) as *const u8), (9110 as i32), ((b"next state %d, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    return rc;
}

// source line 9115
unsafe extern "C" fn __cam_isp_ctx_unlink_in_acquired(mut ctx: *mut cam_context, mut unlink: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    (*(ctx)).link_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).ctx_crm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    (*(ctx_isp)).trigger_id = ((1 as i32)).wrapping_neg();
    (*(ctx_isp)).mswitch_default_apply_delay_max_cnt = (0 as i32);
    atomic_set((((&raw mut (*(ctx_isp)).mswitch_default_apply_delay_ref_cnt)) as *mut atomic_t), (0 as i32));
    return rc;
}

// source line 9131
unsafe extern "C" fn __cam_isp_ctx_get_dev_info_in_acquired(mut ctx: *mut cam_context, mut dev_info: *mut cam_req_mgr_device_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut isp_ctx: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    (*(dev_info)).dev_hdl = (*(ctx)).dev_hdl;
    sized_strscpy((((&raw mut (*(dev_info)).name)) as *mut u8), ((b"cam-isp\0".as_ptr()) as *const u8), (256 as u64));
    (*(dev_info)).dev_id = (((4 as i32)) as u32);
    (*(dev_info)).p_delay = (((1 as i32)) as u32);
    (*(dev_info)).m_delay = (((1 as i32)) as u32);
    (*(dev_info)).trigger = (((1 as i32)) as u32);
    (*(dev_info)).trigger_on = ((1 as i32)) != 0;
    (*(dev_info)).resume_sync_on = ((1 as i32)) != 0;
    (*(isp_ctx)).standby_en = ((1 as i32)) != 0;
    return rc;
}

// source line 9150
#[inline(always)]
unsafe extern "C" fn __cam_isp_context_reset_ctx_params(mut ctx_isp: *mut cam_isp_context) {
    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    (*(ctx_isp)).frame_id = (0 as u64);
    (*(ctx_isp)).sof_timestamp_val = (0 as u64);
    (*(ctx_isp)).boot_timestamp = (0 as u64);
    (*(ctx_isp)).active_req_cnt = (0 as i32);
    (*(ctx_isp)).reported_req_id = (0 as i64);
    (*(ctx_isp)).reported_frame_id = (0 as u64);
    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
    (*(ctx_isp)).congestion_cnt = (0 as u32);
    (*(ctx_isp)).recovery_req_id = (0 as u64);
    (*(ctx_isp)).aeb_error_cnt = (0 as u32);
    (*(ctx_isp)).out_of_sync_cnt = (0 as u32);
    (*(ctx_isp)).sof_dbg_irq_en = ((0 as i32)) != 0;
    (*(ctx_isp)).last_sof_jiffies = (0 as u64);
    (*(ctx_isp)).last_applied_jiffies = (0 as u64);
    (*(ctx_isp)).num_inits_post_flush = (0 as u32);
    (*(ctx_isp)).standby_en = ((0 as i32)) != 0;
}

// source line 9174
unsafe extern "C" fn __cam_isp_ctx_start_dev_in_ready(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut start_isp: cam_isp_start_args = core::mem::zeroed::<cam_isp_start_args>();
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    '__lbl_end: {
        rc = (0 as i32);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        if (((((*(cmd)).session_handle) != ((*(ctx)).session_hdl))) || ((((*(cmd)).dev_handle) != ((*(ctx)).dev_hdl)))) {
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9194 as i32), ((b"Start device with empty configuration, ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        } else {
            req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        }
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        if (!(!((*(ctx_isp)).hw_ctx).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9205 as i32), ((b"Wrong hw context pointer.ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((start_isp).hw_config).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        ((start_isp).hw_config).request_id = (*(req)).request_id;
        ((start_isp).hw_config).hw_update_entries = (*(req_isp)).cfg;
        ((start_isp).hw_config).num_hw_update_entries = (*(req_isp)).num_cfg;
        ((start_isp).hw_config).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
        ((start_isp).hw_config).init_packet = ((1 as i32)) != 0;
        ((start_isp).hw_config).reapply_type = (0 as u32);
        ((start_isp).hw_config).cdm_reset_before_apply = ((0 as i32)) != 0;
        (start_isp).is_internal_start = ((0 as i32)) != 0;
        (*(ctx_isp)).last_applied_req_id = (((*(req)).request_id) as i64);
        if (((*(ctx)).state) == ((((4 as i32)) as u32))) {
            (start_isp).start_only = ((1 as i32)) != 0;
        } else {
            (start_isp).start_only = ((0 as i32)) != 0;
        }
        __cam_isp_context_reset_ctx_params(ctx_isp);
        (*(ctx_isp)).substate_activated = (((if ((((*(ctx_isp)).rdi_only_context) as i32)) != 0 { (1 as i32) } else { (if ((*(req_isp)).num_fence_map_out) != 0 { (2 as i32) } else { (0 as i32) }) })) as u32);
        atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
            }
        }
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        if ((((((*(ctx_isp)).offline_context) as i32)) != 0) && ((!(((*(req_isp)).num_fence_map_out) != 0)))) {
            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
            __cam_isp_ctx_move_req_to_free_list(ctx, req);
            atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (1 as i32));
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9254 as i32), ((b"Move pending req: %lld to free list(cnt: %d) offline ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        } else {
            if ((((((*(ctx_isp)).rdi_only_context) as i32)) != 0) || ((!(((*(req_isp)).num_fence_map_out) != 0)))) {
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head));
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9259 as i32), ((b"Move pending req: %lld to wait list(cnt: %d) ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            } else {
                list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).active_req_list)) as *mut list_head));
                { let __lp = ((&raw mut (*(ctx_isp)).active_req_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if ((*(ctx_isp)).init_pending_req_cnt) != 0 {
                    { let __lp = ((&raw mut (*(ctx_isp)).init_pending_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9269 as i32), ((b"Move pending req: %lld to active list(cnt: %d) ctx %u link: 0x%x offline %d\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (((*(ctx_isp)).offline_context) as i32));
 };
}
 };
            }
        }
        (*(ctx)).state = (((5 as i32)) as u32);
        trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_start).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (start_isp))) as *mut cam_isp_start_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9283 as i32), ((b"Start HW failed, ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx)).state = (((3 as i32)) as u32);
            if ((((rc) == (((110 as i32)).wrapping_neg()))) && (((((isp_ctx_debug).enable_cdm_cmd_buff_dump) as i32)) != 0)) {
                rc = cam_isp_ctx_dump_req(req_isp, (0 as u64), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), ((0 as i32)) != 0);
            }
            trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
            list_add((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head));
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_start_dev_in_ready\0".as_ptr()) as *const u8), (9294 as i32), ((b"start device success ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 9300
unsafe extern "C" fn __cam_isp_ctx_unlink_in_ready(mut ctx: *mut cam_context, mut unlink: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*(ctx)).link_hdl = ((1 as i32)).wrapping_neg();
    (*(ctx)).ctx_crm_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_crm_cb);
    (*(ctx)).state = (((2 as i32)) as u32);
    trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    return rc;
}

// source line 9313
unsafe extern "C" fn __cam_isp_ctx_stop_dev_in_activated_unlock(mut ctx: *mut cam_context, mut stop_cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut stop: cam_hw_stop_args = core::mem::zeroed::<cam_hw_stop_args>();
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut stop_isp: cam_isp_stop_args = { let mut __init: cam_isp_stop_args = core::mem::zeroed();
__init.hw_stop_cmd = (0 as u32);
__init };
    spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    (*(ctx_isp)).substate_activated = (((6 as i32)) as u32);
    spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    if !((*(ctx_isp)).hw_ctx).is_null() {
        (stop).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (stop_isp).hw_stop_cmd = (((1 as i32)) as u32);
        (stop_isp).stop_only = ((0 as i32)) != 0;
        (stop_isp).is_internal_stop = ((0 as i32)) != 0;
        (stop).args = (((((&raw mut (stop_isp))) as *mut cam_isp_stop_args)) as *mut core::ffi::c_void);
        (((*((*(ctx)).hw_mgr_intf)).hw_stop).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (stop))) as *mut cam_hw_stop_args)) as *mut core::ffi::c_void));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9345 as i32), ((b"next Substate[%s], ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if ((!((*(ctx)).ctx_crm_intf).is_null()) && (((*((*(ctx)).ctx_crm_intf)).notify_stop).is_some())) {
        let mut notify: cam_req_mgr_notify_stop = core::mem::zeroed::<cam_req_mgr_notify_stop>();
        (notify).link_hdl = (*(ctx)).link_hdl;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9354 as i32), ((b"Notify CRM about device stop ctx %u link 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        (((*((*(ctx)).ctx_crm_intf)).notify_stop).unwrap_unchecked())((((&raw mut (notify))) as *mut cam_req_mgr_notify_stop));
    } else {
        if (!((*(ctx_isp)).offline_context)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9358 as i32), ((b"cb not present, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9367 as i32), ((b"signal fence in pending list. fence num %d ctx:%u, link: 0x%x\0".as_ptr()) as *const u8), (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_2; }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                    cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                    rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9386 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                    ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                }
            }
        }
        __cam_isp_ctx_move_req_to_free_list(ctx, req);
    }
    '__kf_loop_3: while (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9403 as i32), ((b"signal fence in wait list. fence num %d ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_4; }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                    cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                    rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9422 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                    ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                }
            }
        }
        __cam_isp_ctx_move_req_to_free_list(ctx, req);
    }
    '__kf_loop_5: while (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
        req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
        cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9440 as i32), ((b"signal fence in active list. fence num %d ctx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(req_isp)).num_fence_map_out, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        {
            i = (0 as u32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req_isp)).num_fence_map_out))) { break '__kf_loop_6; }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id) != (((1 as i32)).wrapping_neg())) {
                    cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                }
                if ((((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id) > ((0 as i32))) {
                    rc = cam_sync_signal(((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (((4 as i32)) as u32), (((58 as i32)) as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9459 as i32), ((b"Early sync=%d for req=%llu failed with rc=%d ctx:%u link[0x%x]\0".as_ptr()) as *const u8), ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id, (*(req)).request_id, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    }
                    ((*((*(req_isp)).fence_map_out).wrapping_offset((i) as isize))).early_sync_id = ((1 as i32)).wrapping_neg();
                }
            }
        }
        __cam_isp_ctx_move_req_to_free_list(ctx, req);
    }
    (*(ctx_isp)).frame_id = (0 as u64);
    (*(ctx_isp)).active_req_cnt = (0 as i32);
    (*(ctx_isp)).reported_req_id = (0 as i64);
    (*(ctx_isp)).reported_frame_id = (0 as u64);
    (*(ctx_isp)).last_applied_req_id = (0 as i64);
    ((*(ctx_isp)).req_info).last_bufdone_req_id = (0 as i64);
    (*(ctx_isp)).bubble_frame_cnt = (0 as u32);
    (*(ctx_isp)).congestion_cnt = (0 as u32);
    (*(ctx_isp)).sof_dbg_irq_en = ((0 as i32)) != 0;
    atomic_set((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
    atomic_set((((&raw mut (*(ctx_isp)).rxd_epoch)) as *mut atomic_t), (0 as i32));
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    atomic64_set((((&raw mut ((*(ctx_isp)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
    __cam_isp_ctx_reset_fcg_tracker(ctx);
    {
        i = (0 as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_7; }
            atomic64_set((((((((&raw mut ((*(ctx_isp)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9491 as i32), ((b"Stop device success next state %d on ctx %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    if (!(!(stop_cmd).is_null())) {
        rc = __cam_isp_ctx_unlink_in_ready(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_dev_link_setup));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_stop_dev_in_activated_unlock\0".as_ptr()) as *const u8), (9497 as i32), ((b"Unlink failed rc=%d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        }
    }
    return rc;
}

// source line 9502
unsafe extern "C" fn __cam_isp_ctx_stop_dev_in_activated(mut ctx: *mut cam_context, mut cmd: *mut cam_start_stop_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    __cam_isp_ctx_stop_dev_in_activated_unlock(ctx, cmd);
    (*(ctx_isp)).init_received = ((0 as i32)) != 0;
    (*(ctx_isp)).init_pending_req_cnt = (0 as u32);
    (*(ctx)).state = (((2 as i32)) as u32);
    trace_cam_context_state(((b"ISP\0".as_ptr()) as *const u8), ctx);
    return rc;
}

// source line 9517
unsafe extern "C" fn __cam_isp_ctx_release_dev_in_activated(mut ctx: *mut cam_context, mut cmd: *mut cam_release_dev_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __cam_isp_ctx_stop_dev_in_activated_unlock(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_start_stop_dev_cmd));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_dev_in_activated\0".as_ptr()) as *const u8), (9525 as i32), ((b"Stop device failed rc=%d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    rc = __cam_isp_ctx_release_dev_in_top_state(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_dev_in_activated\0".as_ptr()) as *const u8), (9530 as i32), ((b"Release device failed rc=%d ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 9535
unsafe extern "C" fn __cam_isp_ctx_release_hw_in_activated(mut ctx: *mut cam_context, mut cmd: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __cam_isp_ctx_stop_dev_in_activated_unlock(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_start_stop_dev_cmd));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_hw_in_activated\0".as_ptr()) as *const u8), (9543 as i32), ((b"Stop device failed rc=%d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    rc = __cam_isp_ctx_release_hw_in_top_state(ctx, cmd);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_release_hw_in_activated\0".as_ptr()) as *const u8), (9548 as i32), ((b"Release hw failed rc=%d, ctx %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 9553
unsafe extern "C" fn __cam_isp_ctx_link_pause(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (hw_cmd_args).cmd_type = (0 as u32);
    (isp_hw_cmd_args).cmd_type = (((1 as i32)) as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    return rc;
}

// source line 9569
unsafe extern "C" fn __cam_isp_ctx_link_resume(mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    (hw_cmd_args).cmd_type = (0 as u32);
    (isp_hw_cmd_args).cmd_type = (((2 as i32)) as u32);
    ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
    rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
    return rc;
}

// source line 9585
unsafe extern "C" fn __cam_isp_ctx_reset_and_recover(mut skip_resume: bool, mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut stop_isp: cam_isp_stop_args = core::mem::zeroed::<cam_isp_stop_args>();
    let mut stop_args: cam_hw_stop_args = core::mem::zeroed::<cam_hw_stop_args>();
    let mut start_isp: cam_isp_start_args = core::mem::zeroed::<cam_isp_start_args>();
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = core::mem::zeroed::<cam_isp_hw_cmd_args>();
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_isp: *mut cam_isp_ctx_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_req);
    '__lbl_end: {
        rc = (0 as i32);
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        if ((*(ctx_isp)).active_req_cnt) != 0 {
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9605 as i32), ((b"Active list not empty: %u in ctx: %u on link: 0x%x, retry recovery for req: %lld after buf_done\0".as_ptr()) as *const u8), (*(ctx_isp)).active_req_cnt, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).recovery_req_id);
 };
            break '__lbl_end;
        }
        if (((*(ctx)).state) != ((((5 as i32)) as u32))) {
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9614 as i32), ((b"In wrong state %d, for recovery ctx: %u in link: 0x%x recovery req: %lld\0".as_ptr()) as *const u8), (*(ctx)).state, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).recovery_req_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (list_empty((((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head)) as *const list_head))) != 0 {
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9624 as i32), ((b"Failed to reset and recover last_applied_req: %llu in ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).last_applied_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(!((*(ctx_isp)).hw_ctx).is_null())) {
            spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9633 as i32), ((b"Invalid hw context pointer ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(ctx_isp)).substate_activated = (((6 as i32)) as u32);
        atomic_set((((&raw mut (*(ctx_isp)).unserved_rup)) as *mut atomic_t), (0 as i32));
        req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        req_isp = (((*(req)).req_priv) as *mut cam_isp_ctx_req);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9650 as i32), ((b"Trigger Halt, Reset & Resume for req: %llu ctx: %u in state: %d link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).state, (*(ctx)).link_hdl);
 };
        (stop_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (stop_isp).hw_stop_cmd = (((1 as i32)) as u32);
        (stop_isp).stop_only = ((1 as i32)) != 0;
        (stop_isp).is_internal_stop = ((1 as i32)) != 0;
        (stop_args).args = (((((&raw mut (stop_isp))) as *mut cam_isp_stop_args)) as *mut core::ffi::c_void);
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_stop).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (stop_args))) as *mut cam_hw_stop_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9661 as i32), ((b"Failed to stop HW rc: %d ctx: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9665 as i32), ((b"Stop HW success ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        if skip_resume {
            atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9673 as i32), ((b"Halting streaming off IFE/SFE ctx: %u last_applied_req: %lld [recovery_req: %lld] on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx_isp)).last_applied_req_id, (*(ctx_isp)).recovery_req_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        (hw_cmd_args).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        (hw_cmd_args).cmd_type = (0 as u32);
        (isp_hw_cmd_args).cmd_type = (((2 as i32)) as u32);
        ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9685 as i32), ((b"Failed to resume HW rc: %d ctx: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9689 as i32), ((b"Resume call success ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        ((start_isp).hw_config).ctxt_to_hw_map = (*(ctx_isp)).hw_ctx;
        ((start_isp).hw_config).request_id = (*(req)).request_id;
        ((start_isp).hw_config).hw_update_entries = (*(req_isp)).cfg;
        ((start_isp).hw_config).num_hw_update_entries = (*(req_isp)).num_cfg;
        ((start_isp).hw_config).r#priv = (((((&raw mut (*(req_isp)).hw_update_data)) as *mut cam_isp_prepare_hw_update_data)) as *mut core::ffi::c_void);
        ((start_isp).hw_config).init_packet = ((1 as i32)) != 0;
        ((start_isp).hw_config).reapply_type = (((1 as i32)) as u32);
        ((start_isp).hw_config).cdm_reset_before_apply = ((0 as i32)) != 0;
        (start_isp).start_only = ((1 as i32)) != 0;
        (start_isp).is_internal_start = ((1 as i32)) != 0;
        __cam_isp_context_reset_internal_recovery_params(ctx_isp);
        (*(ctx_isp)).substate_activated = (((if ((((*(ctx_isp)).rdi_only_context) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_start).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (start_isp))) as *mut cam_isp_start_args)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9710 as i32), ((b"Start HW failed, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            (*(ctx)).state = (((3 as i32)) as u32);
            break '__lbl_end;
        }
        (*(req_isp)).reapply_type = (((2 as i32)) as u32);
        __cam_isp_ctx_notify_v4l2_error_event((((7 as i32)) as u32), (0 as u32), (*(req)).request_id, ctx);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_ctx_reset_and_recover\0".as_ptr()) as *const u8), (9725 as i32), ((b"Internal Start HW success ctx %u on link: 0x%x for req: %llu MUP: [en: %s val: %u]\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(req)).request_id, (if (((((*(req_isp)).hw_update_data).mup_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*(req_isp)).hw_update_data).mup_val);
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 9731
unsafe extern "C" fn __cam_isp_ctx_try_internal_recovery_for_bubble(mut error_req_id: i64, mut ctx: *mut cam_context) -> bool {
    let mut rc: i32 = 0 as i32;
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    '__lbl_error: {
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        if ((((((isp_ctx_debug).disable_internal_recovery_mask) as u64)) & ((4 as u64)))) != 0 {
            return ((0 as i32)) != 0;
        }
        if (!((atomic_read((((((&raw mut (*(ctx_isp)).process_bubble)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            return ((0 as i32)) != 0;
        }
        if (((*(ctx_isp)).last_applied_req_id) < (error_req_id)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_try_internal_recovery_for_bubble\0".as_ptr()) as *const u8), (9751 as i32), ((b"Skip trying for internal recovery last applied: %lld error_req: %lld for ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).last_applied_req_id, error_req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return ((0 as i32)) != 0;
        }
        if (__cam_isp_ctx_validate_for_req_reapply_util(ctx_isp)) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_try_internal_recovery_for_bubble\0".as_ptr()) as *const u8), (9758 as i32), ((b"Internal recovery not possible for ctx: %u on link: 0x%x req: %lld [last_applied: %lld]\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, error_req_id, (*(ctx_isp)).last_applied_req_id);
 };
            return ((0 as i32)) != 0;
        }
        atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (1 as i32));
        rc = __cam_isp_ctx_reset_and_recover(((0 as i32)) != 0, ctx);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_try_internal_recovery_for_bubble\0".as_ptr()) as *const u8), (9768 as i32), ((b"Internal recovery failed in ctx: %u on link: 0x%x req: %lld [last_applied: %lld]\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, error_req_id, (*(ctx_isp)).last_applied_req_id);
 };
            atomic_set((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t), (0 as i32));
            break '__lbl_error;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_try_internal_recovery_for_bubble\0".as_ptr()) as *const u8), (9775 as i32), ((b"Internal recovery done in ctx: %u on link: 0x%x req: %lld [last_applied: %lld]\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, error_req_id, (*(ctx_isp)).last_applied_req_id);
 };
}
 };
        return ((1 as i32)) != 0;
    } // label: error
    return ((0 as i32)) != 0;
    false
}

// source line 9783
unsafe extern "C" fn __cam_isp_ctx_process_evt(mut ctx: *mut cam_context, mut link_evt_data: *mut cam_req_mgr_link_evt_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut hw_cmd_args: cam_hw_cmd_args = core::mem::zeroed::<cam_hw_cmd_args>();
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = { let mut __init: cam_isp_hw_cmd_args = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    if (((((((*(ctx)).state) == ((((2 as i32)) as u32)))) && ((((*(link_evt_data)).evt_type) != ((((1 as i32)) as u32)))))) && ((((*(link_evt_data)).evt_type) != ((((7 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_process_evt\0".as_ptr()) as *const u8), (9797 as i32), ((b"Get unexpect evt:%d in acquired state, ctx: %u on link: 0x%x\0".as_ptr()) as *const u8), (*(link_evt_data)).evt_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(link_evt_data)).evt_type) as i128) {
        0 | 6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = __cam_isp_ctx_link_pause(ctx);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = __cam_isp_ctx_link_resume(ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = __cam_isp_ctx_issue_resume_util(ctx);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = __cam_isp_ctx_trigger_reg_dump((((3 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_process_evt\0".as_ptr()) as *const u8), (9819 as i32), ((b"Reg dump on sof freeze failed ctx:%d rc:%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, rc);
 };
            }
            rc = __cam_isp_ctx_handle_sof_freeze_evt(ctx);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            {
                let mut internal_recovery_skipped: bool = ((0 as i32)) != 0;
                if (((*(ctx)).state) == ((((5 as i32)) as u32))) {
                    if (*(link_evt_data)).try_for_recovery {
                        internal_recovery_skipped = __cam_isp_ctx_try_internal_recovery_for_bubble((((*(link_evt_data)).req_id) as i64), ctx);
                    }
                    if (!(internal_recovery_skipped)) {
                        rc = __cam_isp_ctx_trigger_reg_dump((((3 as i32)) as u32), ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_prepare_hw_update_data));
                    }
                }
                (*(link_evt_data)).try_for_recovery = internal_recovery_skipped;
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((((((*(link_evt_data)).u).properties_mask) as u64)) & ((1 as u64)))) != 0 {
                (*(ctx_isp)).vfps_aux_context = ((1 as i32)) != 0;
            } else {
                (*(ctx_isp)).vfps_aux_context = ((0 as i32)) != 0;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_process_evt\0".as_ptr()) as *const u8), (9846 as i32), ((b"vfps_aux_context:%s on ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (if ((((*(ctx_isp)).vfps_aux_context) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            {
                (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
                (hw_cmd_args).cmd_type = (0 as u32);
                (isp_hw_cmd_args).cmd_type = (((13 as i32)) as u32);
                (((isp_hw_cmd_args).u).drv_info).req_id = (*(link_evt_data)).req_id;
                (((isp_hw_cmd_args).u).drv_info).frame_duration = (((*(link_evt_data)).u).frame_info).frame_duration;
                (((isp_hw_cmd_args).u).drv_info).blanking_duration = (((*(link_evt_data)).u).frame_info).blanking_duration;
                ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
                rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_process_evt\0".as_ptr()) as *const u8), (9864 as i32), ((b"Failed to process drv info on ctx:%u link:0x%x, req_id:%llu rc:%d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(link_evt_data)).req_id, rc);
 };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_process_evt\0".as_ptr()) as *const u8), (9870 as i32), ((b"Unsupported event type: 0x%x on ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(link_evt_data)).evt_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 9878
unsafe extern "C" fn __cam_isp_ctx_unlink_in_activated(mut ctx: *mut cam_context, mut unlink: *mut cam_req_mgr_core_dev_link_setup) -> i32 {
    let mut rc: i32 = (0 as i32);
    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_unlink_in_activated\0".as_ptr()) as *const u8), (9885 as i32), ((b"Received unlink in activated state. It's unexpected, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    rc = __cam_isp_ctx_stop_dev_in_activated_unlock(ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_start_stop_dev_cmd));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_unlink_in_activated\0".as_ptr()) as *const u8), (9890 as i32), ((b"Stop device failed rc=%d, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    rc = __cam_isp_ctx_unlink_in_ready(ctx, unlink);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_ctx_unlink_in_activated\0".as_ptr()) as *const u8), (9895 as i32), ((b"Unlink failed rc=%d, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 9900
unsafe extern "C" fn __cam_isp_ctx_apply_req(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_ops: *mut cam_ctx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_ops);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    trace_cam_apply_req(((b"ISP\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(apply)).request_id, (*(apply)).link_hdl);
    cam_debug_record_key_message((3 as i32), ((ctx) as *mut core::ffi::c_void), ((apply) as *mut core::ffi::c_void), (*(apply)).request_id, ((1 as i32)).wrapping_neg(), (4 as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_req\0".as_ptr()) as *const u8), (9914 as i32), ((b"Enter: apply req in Substate[%s] request_id:%lld, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(apply)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    ctx_ops = (((((*(ctx_isp)).substate_machine).wrapping_offset(((*(ctx_isp)).substate_activated) as isize))) as *mut cam_ctx_ops);
    if (((*(ctx_ops)).crm_ops).apply_req).is_some() {
        rc = ((((*(ctx_ops)).crm_ops).apply_req).unwrap_unchecked())(ctx, apply);
    } else {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_req\0".as_ptr()) as *const u8), (9922 as i32), ((b"No handle function in activated Substate[%s], ctx: %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
        rc = ((14 as i32)).wrapping_neg();
    }
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_req\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_req\0".as_ptr()) as *const u8), (9930 as i32), ((b"Apply failed in active Substate[%s] rc %d, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
    }
    return rc;
}

// source line 9934
unsafe extern "C" fn __cam_isp_ctx_apply_default_settings(mut ctx: *mut cam_context, mut apply: *mut cam_req_mgr_apply_request) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctx_ops: *mut cam_ctx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_ops);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut fcg_tracker: *mut cam_isp_fcg_prediction_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_fcg_prediction_tracker);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    if (!(((((*(apply)).trigger_point) & ((*(ctx_isp)).subscribe_event))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (9949 as i32), ((b"Trigger: %u not subscribed for: %u, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(apply)).trigger_point, (*(ctx_isp)).subscribe_event, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return (0 as i32);
    }
    if (((*(apply)).trigger_point) != ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    if (atomic_read((((((&raw mut (*(ctx_isp)).internal_recovery_set)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return __cam_isp_ctx_reset_and_recover(((0 as i32)) != 0, ctx);
    }
    fcg_tracker = (((&raw mut (*(ctx_isp)).fcg_tracker)) as *mut cam_isp_fcg_prediction_tracker);
    if (((*(ctx_isp)).frame_id) != ((((1 as i32)) as u64))) {
        { let __lp = ((&raw mut (*(fcg_tracker)).num_skipped)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (9966 as i32), ((b"Apply default settings, number of previous continuous skipped frames: %d, ctx_id: %d\0".as_ptr()) as *const u8), (*(fcg_tracker)).num_skipped, (*(ctx)).ctx_id);
 };
}
 };
    if ((*(ctx_isp)).init_pending_req_cnt) != 0 {
        spin_lock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        req = { {
}
((((((((*((((&raw mut (*(ctx)).pending_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
        spin_unlock_bh((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        (*(apply)).request_id = (*(req)).request_id;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (9977 as i32), ((b"Apply request:%lld in Substate:%d on link:0x%x\0".as_ptr()) as *const u8), (*(apply)).request_id, (*(ctx_isp)).substate_activated, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        { let __lp = ((&raw mut (*(ctx_isp)).init_pending_req_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        return __cam_isp_ctx_apply_req_in_epoch(ctx, apply);
    }
    __cam_isp_ctx_handle_reg_dump(ctx);
    if ((((((*(ctx_isp)).use_default_apply) as i32)) != 0) || (((((((*(ctx_isp)).mode_switch_en) as i32)) != 0) && (((((*(ctx_isp)).handle_mswitch) as i32)) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (9999 as i32), ((b"Enter: apply req in Substate:%d request _id:%lld ctx:%u on link:0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).substate_activated, (*(apply)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
        ctx_ops = (((((*(ctx_isp)).substate_machine).wrapping_offset(((*(ctx_isp)).substate_activated) as isize))) as *mut cam_ctx_ops);
        if (((*(ctx_ops)).crm_ops).notify_frame_skip).is_some() {
            rc = ((((*(ctx_ops)).crm_ops).notify_frame_skip).unwrap_unchecked())(ctx, apply);
        } else {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (10008 as i32), ((b"No handle function in activated substate %d, ctx:%u on link:0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).substate_activated, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
            rc = ((14 as i32)).wrapping_neg();
        }
        if (rc) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"__cam_isp_ctx_apply_default_settings\0".as_ptr()) as *const u8), (10015 as i32), ((b"Apply default failed in active substate %d rc %d ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_isp)).substate_activated, rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
 };
        }
        atomic_set((((&raw mut (*(ctx_isp)).last_applied_default)) as *mut atomic_t), (1 as i32));
    }
    return rc;
}

// source line 10022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __cam_isp_ctx_notify_cpas(mut ctx: *mut cam_context, mut evt_id: u32) {
    let mut request_id: u64 = (0 as u64);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut ctx_evt_id_string: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    match ((evt_id) as i128) {
        1 => '__kf_sw_1: {
            if (!((list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                request_id = (*(req)).request_id;
            } else {
                request_id = (0 as u64);
            }
            if (((((*(ctx_isp)).substate_activated) == ((((2 as i32)) as u32)))) && ((!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)))) {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                request_id = (*(req)).request_id;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_cpas\0".as_ptr()) as *const u8), (10041 as i32), ((b"EPCR notify cpas\0".as_ptr()) as *const u8));
 };
}
 };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                request_id = (*(req)).request_id;
            } else {
                request_id = (0 as u64);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (list_empty((((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                if (!((list_empty((((((&raw mut (*(ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                    req = { {
}
((((((((*((((&raw mut (*(ctx)).active_req_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                    request_id = (*(req)).request_id;
                } else {
                    request_id = (0 as u64);
                }
            } else {
                req = { {
}
((((((((*((((&raw mut (*(ctx)).wait_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                request_id = (*(req)).request_id;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    snprintf((((&raw mut (ctx_evt_id_string))) as *mut u8), (128u64), ((b"%s_frame[%llu]_%s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx)).ctx_id_string)) as *mut u8), (*(ctx_isp)).frame_id, cam_isp_hw_evt_type_to_string(evt_id));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_notify_cpas\0".as_ptr()) as *const u8), (10078 as i32), ((b"Substate[%s] ctx: %s frame: %llu evt: %s req: %llu\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (((&raw mut (*(ctx)).ctx_id_string)) as *mut u8), (*(ctx_isp)).frame_id, cam_isp_hw_evt_type_to_string(evt_id), request_id);
 };
}
 };
    cam_cpas_notify_event((((((&raw mut (ctx_evt_id_string))) as *mut u8)) as *const u8), ((request_id) as i32));
}

// source line 10082
unsafe extern "C" fn __cam_isp_ctx_handle_irq_in_activated(mut context: *mut core::ffi::c_void, mut evt_id: u32, mut evt_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut irq_ops: *mut cam_isp_ctx_irq_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_ctx_irq_ops);
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    let mut ctx_isp: *mut cam_isp_context = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    spin_lock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    trace_cam_isp_activated_irq(ctx, (*(ctx_isp)).substate_activated, evt_id, __cam_isp_ctx_get_event_ts(evt_id, evt_data));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_irq_in_activated\0".as_ptr()) as *const u8), (10098 as i32), ((b"Enter: State %d, Substate[%s], evt id %d, ctx:%u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), evt_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    irq_ops = (((((*(ctx_isp)).substate_machine_irq).wrapping_offset(((*(ctx_isp)).substate_activated) as isize))) as *mut cam_isp_ctx_irq_ops);
    if ((*((((&raw mut (*(irq_ops)).irq_ops)) as *mut Option<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>)).wrapping_offset((evt_id) as isize))).is_some() {
        rc = (((*((((&raw mut (*(irq_ops)).irq_ops)) as *mut Option<unsafe extern "C" fn(*mut cam_isp_context, *mut core::ffi::c_void) -> i32>)).wrapping_offset((evt_id) as isize))).unwrap_unchecked())(ctx_isp, evt_data);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_irq_in_activated\0".as_ptr()) as *const u8), (10107 as i32), ((b"No handle function for Substate[%s], evt id %d, ctx:%u link: 0x%x\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), evt_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    }
    if ((evt_id) == ((0 as u32))) {
        __cam_isp_ctx_dump_state_monitor_array(ctx_isp);
    }
    if ((((((evt_id) == ((((1 as i32)) as u32)))) || (((evt_id) == ((((4 as i32)) as u32)))))) || (((evt_id) == ((((3 as i32)) as u32))))) {
        __cam_isp_ctx_update_frame_timing_record(evt_id, ctx_isp);
    }
    __cam_isp_ctx_notify_cpas(ctx, evt_id);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"__cam_isp_ctx_handle_irq_in_activated\0".as_ptr()) as *const u8), (10121 as i32), ((b"Exit: State %d Substate[%s], ctx: %u link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).state, __cam_isp_ctx_substate_val_to_type((*(ctx_isp)).substate_activated), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
}
 };
    spin_unlock((((&raw mut (*(ctx)).lock)) as *mut spinlock));
    return rc;
}

// source line 10127
unsafe extern "C" fn cam_isp_context_validate_event_notify_injection(mut ctx: *mut cam_context, mut evt_params: *mut cam_hw_inject_evt_param) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut evt_type: u32 = 0 as u32;
    let mut req_id: u64 = (*(evt_params)).req_id;
    evt_type = (((*(evt_params)).u).evt_notify).evt_notify_type;
    match ((evt_type) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut err_evt_params: *mut cam_hw_inject_err_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).err_evt_params)) as *mut cam_hw_inject_err_evt_param);
                match (((*(err_evt_params)).err_type) as i128) {
                    3 | 4 | 5 | 7 => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10152 as i32), ((b"Invalid error type: %u for error event injection err type: %u req id: %llu ctx id: %u link: 0x%x dev hdl: %d\0".as_ptr()) as *const u8), (*(err_evt_params)).err_type, (*(err_evt_params)).err_code, req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).dev_hdl);
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10159 as i32), ((b"Inject ERR evt: err code: %u err type: %u req id: %llu ctx id: %u link: 0x%x dev hdl: %d\0".as_ptr()) as *const u8), (*(err_evt_params)).err_code, (*(err_evt_params)).err_type, req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).dev_hdl);
 };
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut pf_evt_params: *mut cam_hw_inject_pf_evt_param = (((&raw mut ((((*(evt_params)).u).evt_notify).u).pf_evt_params)) as *mut cam_hw_inject_pf_evt_param);
                let mut non_fatal_en: bool = false;
                rc = cam_smmu_is_cb_non_fatal_fault_en((*(ctx)).img_iommu_hdl, (((&raw mut (non_fatal_en))) as *mut bool));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10171 as i32), ((b"Fail to query whether device's cb has non-fatal enabled rc:%d, ctx id: %u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    return rc;
                }
                if (!(non_fatal_en)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10178 as i32), ((b"Fail to inject pagefault event notif. Pagefault fatal for ISP,ctx:%u link:0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10185 as i32), ((b"Inject PF evt: req_id:%llu ctx:%u link:0x%x dev hdl:%d ctx found:%hhu\0".as_ptr()) as *const u8), req_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).dev_hdl, (((*(pf_evt_params)).ctx_found) as i32));
 };
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_validate_event_notify_injection\0".as_ptr()) as *const u8), (10190 as i32), ((b"Event notification type not supported: %u, ctx: %u link: 0x%x\0".as_ptr()) as *const u8), evt_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 10197
unsafe extern "C" fn cam_isp_context_inject_evt(mut context: *mut core::ffi::c_void, mut evt_args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut evt_params: *mut cam_hw_inject_evt_param = ((evt_args) as *mut cam_hw_inject_evt_param);
    let mut rc: i32 = (0 as i32);
    if (((!(!(ctx).is_null()))) || ((!(!(evt_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_inject_evt\0".as_ptr()) as *const u8), (10207 as i32), ((b"Invalid params ctx %s event args %s\0".as_ptr()) as *const u8), (if !(ctx).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
    if (((((*(evt_params)).inject_id) as i32)) == ((1 as i32))) {
        rc = cam_isp_context_validate_event_notify_injection(ctx, evt_params);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_inject_evt\0".as_ptr()) as *const u8), (10217 as i32), ((b"Event notif injection failed validation rc:%d, ctx:%u link:0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            return rc;
        }
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_inject_evt\0".as_ptr()) as *const u8), (10222 as i32), ((b"Bufdone err injection %u not supported by ISP,ctx:%u link:0x%x\0".as_ptr()) as *const u8), (((*(evt_params)).inject_id) as i32), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(ctx_isp)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), ((evt_params) as *const core::ffi::c_void), (32u64));
    ((*(ctx_isp)).evt_inject_params).is_valid = ((1 as i32)) != 0;
    return rc;
}

// source line 10339
unsafe extern "C" fn cam_isp_context_hw_recovery(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = ((r#priv) as *mut cam_context);
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    if ((*((*(ctx)).hw_mgr_intf)).hw_recovery).is_some() {
        rc = (((*((*(ctx)).hw_mgr_intf)).hw_recovery).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, data);
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_hw_recovery\0".as_ptr()) as *const u8), (10348 as i32), ((b"hw mgr doesn't support recovery, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
}

// source line 10353
unsafe extern "C" fn cam_isp_context_find_faulted_context(mut ctx: *mut cam_context, mut req_list: *mut list_head, mut pf_args: *mut cam_hw_dump_pf_args, mut found: *mut bool) {
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut req_temp: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut rc: i32 = 0 as i32;
    (*(found)) = ((0 as i32)) != 0;
    {
        { { let __v: *mut cam_ctx_request = { {
}
((((((((*(req_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_ctx_request = req_temp; req = __v; __v }; { let __v: *mut cam_ctx_request = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(req)).list)) as *mut list_head)) as *const list_head), ((req_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_find_faulted_context\0".as_ptr()) as *const u8), (10363 as i32), ((b"List req_id: %llu ctx id: %u link: 0x%x\0".as_ptr()) as *const u8), (*(req)).request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            rc = cam_context_dump_pf_info_to_hw(ctx, pf_args, (((&raw mut (*(req)).pf_data)) as *mut cam_hw_mgr_pf_request_info));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_find_faulted_context\0".as_ptr()) as *const u8), (10368 as i32), ((b"Failed to dump pf info, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
            }
            if ((((*(pf_args)).pf_context_info).mem_type) != ((0 as u32))) {
                (*(found)) = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
}

// source line 10380
unsafe extern "C" fn cam_isp_context_dump_requests(mut data: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) -> i32 {
    let mut ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut ctx_isp: *mut cam_isp_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_context);
    let mut pf_args: *mut cam_hw_dump_pf_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_dump_pf_args);
    let mut rc: i32 = 0 as i32;
    let mut found: bool = false;
    '__lbl_end: {
        ctx = ((data) as *mut cam_context);
        pf_args = ((args) as *mut cam_hw_dump_pf_args);
        rc = (0 as i32);
        if (((!(!(ctx).is_null()))) || ((!(!(pf_args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10390 as i32), ((b"Invalid ctx %pK or pf args %pK\0".as_ptr()) as *const u8), ctx, pf_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        if (!(!(ctx_isp).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10396 as i32), ((b"Invalid isp ctx\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (*(pf_args)).handle_sec_pf {
            break '__lbl_end;
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10405 as i32), ((b"Iterating over active list for isp ctx %u link: 0x%x state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
        cam_isp_context_find_faulted_context(ctx, (((&raw mut (*(ctx)).active_req_list)) as *mut list_head), pf_args, (((&raw mut (found))) as *mut bool));
        if found {
            break '__lbl_end;
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10413 as i32), ((b"Iterating over waiting list of isp ctx %u link: 0x%x state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
        cam_isp_context_find_faulted_context(ctx, (((&raw mut (*(ctx)).wait_req_list)) as *mut list_head), pf_args, (((&raw mut (found))) as *mut bool));
        if found {
            break '__lbl_end;
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10429 as i32), ((b"Iterating over pending req list of isp ctx %u link: 0x%x state %d\0".as_ptr()) as *const u8), (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx)).state);
 };
        cam_isp_context_find_faulted_context(ctx, (((&raw mut (*(ctx)).pending_req_list)) as *mut list_head), pf_args, (((&raw mut (found))) as *mut bool));
        if found {
            break '__lbl_end;
        }
    } // label: end
    if (((*(pf_args)).pf_context_info).resource_type) != 0 {
        ctx_isp = (((*(ctx)).ctx_priv) as *mut cam_isp_context);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10444 as i32), ((b"Page fault on resource:%s (0x%x) ctx id:%u link: 0x%x frame id:%d reported id:%lld applied id:%lld\0".as_ptr()) as *const u8), __cam_isp_resource_handle_id_to_type((*(ctx_isp)).isp_device_type, ((*(pf_args)).pf_context_info).resource_type), ((*(pf_args)).pf_context_info).resource_type, (*(ctx)).ctx_id, (*(ctx)).link_hdl, (*(ctx_isp)).frame_id, (*(ctx_isp)).reported_req_id, (*(ctx_isp)).last_applied_req_id);
 };
    }
    if (((((((*(pf_args)).pf_context_info).ctx_found) as i32)) != 0) || ((((((*(pf_args)).pf_context_info).force_send_pf_evt) as i32)) != 0)) {
        rc = cam_context_send_pf_evt(ctx, pf_args);
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_dump_requests\0".as_ptr()) as *const u8), (10458 as i32), ((b"Failed to notify PF event to userspace rc: %d, ctx id:%u link: 0x%x\0".as_ptr()) as *const u8), rc, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    }
    return rc;
    0 as i32
}

// source line 10463
unsafe extern "C" fn cam_isp_context_handle_message(mut context: *mut core::ffi::c_void, mut msg_type: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw_cmd_args: cam_hw_cmd_args = { let mut __init: cam_hw_cmd_args = core::mem::zeroed();
__init.ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut isp_hw_cmd_args: cam_isp_hw_cmd_args = { let mut __init: cam_isp_hw_cmd_args = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut ctx: *mut cam_context = ((context) as *mut cam_context);
    (hw_cmd_args).ctxt_to_hw_map = (*(ctx)).ctxt_to_hw_map;
    match ((msg_type) as i128) {
        7 => '__kf_sw_1: {
            (hw_cmd_args).cmd_type = (0 as u32);
            (isp_hw_cmd_args).cmd_type = (((11 as i32)) as u32);
            (isp_hw_cmd_args).cmd_data = data;
            ((hw_cmd_args).u).internal_args = (((((&raw mut (isp_hw_cmd_args))) as *mut cam_isp_hw_cmd_args)) as *mut core::ffi::c_void);
            rc = (((*((*(ctx)).hw_mgr_intf)).hw_cmd).unwrap_unchecked())((*((*(ctx)).hw_mgr_intf)).hw_mgr_priv, (((((&raw mut (hw_cmd_args))) as *mut cam_hw_cmd_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_handle_message\0".as_ptr()) as *const u8), (10483 as i32), ((b"Update clock rate failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_handle_message\0".as_ptr()) as *const u8), (10486 as i32), ((b"Invalid message type %d\0".as_ptr()) as *const u8), msg_type);
 };
        },
    }
    return rc;
}

// source line 10491
unsafe extern "C" fn cam_isp_context_debug_register() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(cam_debugfs_available())) {
        return (0 as i32);
    }
    rc = cam_debugfs_create_subdir(((b"isp_ctx\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_debug_register\0".as_ptr()) as *const u8), (10501 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (isp_ctx_debug).dentry = dbgfileptr;
    debugfs_create_u32(((b"enable_state_monitor_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (isp_ctx_debug).dentry, (((&raw mut (isp_ctx_debug).enable_state_monitor_dump)) as *mut u32));
    debugfs_create_u8(((b"enable_cdm_cmd_buffer_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (isp_ctx_debug).dentry, (((&raw mut (isp_ctx_debug).enable_cdm_cmd_buff_dump)) as *mut u8));
    debugfs_create_u32(((b"disable_internal_recovery_mask\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (isp_ctx_debug).dentry, (((&raw mut (isp_ctx_debug).disable_internal_recovery_mask)) as *mut u32));
    return (0 as i32);
}

// source line 10518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_context_init(mut ctx: *mut cam_isp_context, mut ctx_base: *mut cam_context, mut crm_node_intf: *mut cam_req_mgr_kmd_ops, mut hw_intf: *mut cam_hw_mgr_intf, mut ctx_id: u32, mut isp_device_type: u32, mut img_iommu_hdl: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut skip_info: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    let mut temp: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_free_mem: {
            rc = ((1 as i32)).wrapping_neg();
            if (((!(!(ctx).is_null()))) || ((!(!(ctx_base).is_null())))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_init\0".as_ptr()) as *const u8), (10531 as i32), ((b"Invalid Context\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
            memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (44424u64));
            (*(ctx)).base = ctx_base;
            (*(ctx)).frame_id = (0 as u64);
            (*(ctx)).custom_enabled = ((0 as i32)) != 0;
            (*(ctx)).use_frame_header_ts = ((0 as i32)) != 0;
            (*(ctx)).use_default_apply = ((0 as i32)) != 0;
            (*(ctx)).active_req_cnt = (0 as i32);
            (*(ctx)).reported_req_id = (0 as i64);
            (*(ctx)).bubble_frame_cnt = (0 as u32);
            (*(ctx)).congestion_cnt = (0 as u32);
            ((*(ctx)).req_info).last_bufdone_req_id = (0 as i64);
            (*(ctx)).v4l2_event_sub_ids = (0 as u32);
            (*(ctx)).hw_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(ctx)).substate_activated = (0 as u32);
            (*(ctx)).substate_machine = (((&raw mut (cam_isp_ctx_activated_state_machine))) as *mut cam_ctx_ops);
            (*(ctx)).substate_machine_irq = (((&raw mut (cam_isp_ctx_activated_state_machine_irq))) as *mut cam_isp_ctx_irq_ops);
            (*(ctx)).init_timestamp = jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64));
            (*(ctx)).isp_device_type = isp_device_type;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request)).wrapping_offset((i) as isize))).req_priv = (((((((((&raw mut (*(ctx)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))) as *mut cam_isp_ctx_req)) as *mut core::ffi::c_void);
                    ((*((((&raw mut (*(ctx)).req_isp)) as *mut cam_isp_ctx_req)).wrapping_offset((i) as isize))).base = (((((((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request)).wrapping_offset((i) as isize))) as *mut cam_ctx_request);
                }
            }
            rc = cam_context_init(ctx_base, (((&raw const (isp_dev_name))) as *const u8), (((3 as i32)) as u64), ctx_id, crm_node_intf, hw_intf, (((&raw mut (*(ctx)).req_base)) as *mut cam_ctx_request), (((8 as i32)) as u32), img_iommu_hdl);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_init\0".as_ptr()) as *const u8), (10567 as i32), ((b"Camera Context Base init failed, ctx_idx: %u, link: 0x%x\0".as_ptr()) as *const u8), (*(ctx_base)).ctx_id, (*(ctx_base)).link_hdl);
 };
                break '__lbl_err;
            }
            INIT_LIST_HEAD((((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                    skip_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_isp_context_init\0".as_ptr()) as *const u8), (10574 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_skip_frame_info);
                    if (!(!(skip_info).is_null())) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_init\0".as_ptr()) as *const u8), (10578 as i32), ((b"Failed to allocate memory for FCG struct, ctx_idx: %u, link: %x\0".as_ptr()) as *const u8), (*(ctx_base)).ctx_id, (*(ctx_base)).link_hdl);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_mem;
                    }
                    list_add_tail((((&raw mut (*(skip_info)).list)) as *mut list_head), (((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head));
                }
            }
            (*(ctx_base)).state_machine = (((&raw mut (cam_isp_ctx_top_state_machine))) as *mut cam_ctx_ops);
            (*(ctx_base)).ctx_priv = ((ctx) as *mut core::ffi::c_void);
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((84 as i32)))) { break '__kf_loop_3; }
                    ((*((((&raw mut ((*(ctx)).dbg_monitors).state_monitor)) as *mut cam_isp_context_state_monitor)).wrapping_offset((i) as isize))).curr_state = (((7 as i32)) as u32);
                }
            }
            atomic64_set((((&raw mut ((*(ctx)).dbg_monitors).state_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_4; }
                    atomic64_set((((((((&raw mut ((*(ctx)).dbg_monitors).event_record_head)) as *mut atomic64_t)).wrapping_offset((i) as isize))) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                }
            }
            atomic64_set((((&raw mut ((*(ctx)).dbg_monitors).frame_monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
            if (!(!((isp_ctx_debug).dentry).is_null())) {
                cam_isp_context_debug_register();
            }
            return rc;
        } // label: free_mem
        {
            { { let __v: *mut cam_isp_skip_frame_info = { {
}
((((((((*((((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; skip_info = __v; __v }; { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(skip_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; temp = __v; __v } };
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut cam_isp_skip_frame_info = temp; skip_info = __v; __v }; { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(skip_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                list_del((((&raw mut (*(skip_info)).list)) as *mut list_head));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((skip_info) as *const core::ffi::c_void)); } } else { { kvfree(((skip_info) as *const core::ffi::c_void)); } });
                skip_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
            }
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 10618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_context_deinit(mut ctx: *mut cam_isp_context) -> i32 {
    let mut skip_info: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    let mut temp: *mut cam_isp_skip_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
    {
        { { let __v: *mut cam_isp_skip_frame_info = { {
}
((((((((*((((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; skip_info = __v; __v }; { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(skip_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_isp_skip_frame_info = temp; skip_info = __v; __v }; { let __v: *mut cam_isp_skip_frame_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_skip_frame_info) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(skip_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ctx)).fcg_tracker).skipped_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(skip_info)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((skip_info) as *const core::ffi::c_void)); } } else { { kvfree(((skip_info) as *const core::ffi::c_void)); } });
            skip_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_skip_frame_info);
        }
    }
    if !((*(ctx)).base).is_null() {
        cam_context_deinit((*(ctx)).base);
    }
    if (((*(ctx)).substate_activated) != ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_context_deinit\0".as_ptr()) as *const u8), (10635 as i32), ((b"ISP context Substate[%s] is invalid\0".as_ptr()) as *const u8), __cam_isp_ctx_substate_val_to_type((*(ctx)).substate_activated));
 };
    }
    (isp_ctx_debug).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (44424u64));
    return (0 as i32);
}

// source line 10644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_detect_framerate(mut ctx: *mut cam_isp_context, mut interval: u32) {
    let mut timespan: u32 = 0 as u32;
    let mut frame_rate: u64 = 0 as u64;
    if (((((*((*(ctx)).base)).exlink) != ((*((*(ctx)).base)).link_hdl))) || ((((*(ctx)).frame_id) == ((((1 as i32)) as u64))))) {
        (*((*(ctx)).base)).exlink = (*((*(ctx)).base)).link_hdl;
        (*((*(ctx)).base)).dbg_timestamp = (*(ctx)).sof_timestamp_val;
        (*((*(ctx)).base)).dbg_frame = (*(ctx)).frame_id;
    } else {
        match (({ let __a: u64 = (*(ctx)).frame_id; let __b: u64 = ((interval) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i128) {
            0 => '__kf_sw_1: {
                {
                    timespan = (({ let __a: u64 = (((*(ctx)).sof_timestamp_val).wrapping_sub((*((*(ctx)).base)).dbg_timestamp)); let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    frame_rate = { let __a: u64 = (((((*((*(ctx)).base)).batchsize) as u64)).wrapping_mul((((((1000000 as i32)) as u64)).wrapping_mul((((*(ctx)).frame_id).wrapping_sub((*((*(ctx)).base)).dbg_frame)))))); let __b: u64 = ((timespan) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_isp_detect_framerate\0".as_ptr()) as *const u8), (10660 as i32), ((b"link hdl 0x%x frame number %d, Time Span(ms): %d Frame Rate(fps): %d.%03d ctx %d\0".as_ptr()) as *const u8), (*((*(ctx)).base)).link_hdl, (*(ctx)).frame_id, timespan, { let __a: u64 = frame_rate; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, { let __a: u64 = frame_rate; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }, (*((*(ctx)).base)).ctx_id);
 };
}
 };
                    break '__kf_sw_1;
                }
            },
            1 => '__kf_sw_1: {
                {
                    (*((*(ctx)).base)).dbg_timestamp = (*(ctx)).sof_timestamp_val;
                    (*((*(ctx)).base)).dbg_frame = (*(ctx)).frame_id;
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
}

// source line 10674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_get_frame_batchsize(mut ctx: *mut cam_context, mut cpkt: *mut cam_packet) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut hfr_config: *mut cam_isp_resource_hfr_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_hfr_config);
    let mut cpu_addr: u64 = (0 as u64);
    let mut buf_size: u64 = 0 as u64;
    let mut blob_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut blob_type: u32 = 0 as u32;
    let mut blob_size: u32 = 0 as u32;
    let mut blob_block_size: u32 = 0 as u32;
    let mut len_read: u32 = 0 as u32;
    cmd_desc = ((((((((&raw mut (*(cpkt)).payload)) as *mut u64)) as *mut u8)).wrapping_offset(((*(cpkt)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpkt)).num_cmd_buf))) { break '__kf_loop_1; }
            if ((((*(cmd_desc).wrapping_offset((i) as isize))).meta_data) == ((((12 as i32)) as u32))) {
                rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_size))) as *mut u64));
                blob_ptr = (((((cpu_addr) as *mut u8)).wrapping_offset((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as isize)) as *mut u32);
                len_read = (0 as u32);
                '__kf_loop_2: while ((len_read) < (((*(cmd_desc).wrapping_offset((i) as isize))).length)) {
                    blob_type = (((*(blob_ptr))) & ((((255 as i32)) as u32)));
                    blob_size = (((((*(blob_ptr))) & ((4294967040 as u32)))) >> (((8 as i32)) as u32));
                    blob_block_size = (((((4u64)).wrapping_add((({ let __a: u64 = ((((((blob_size) as u64)).wrapping_add((4u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((4u64)))))) as u32);
                    { let __old = len_read; let __nv = __old.wrapping_add(blob_block_size); len_read = __nv; __nv };
                    if ((blob_type) == ((0 as u32))) {
                        hfr_config = (((((blob_ptr).wrapping_offset(((1 as i32)) as isize)) as *mut u8)) as *mut cam_isp_resource_hfr_config);
                        (*(ctx)).batchsize = ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(hfr_config)).port_hfr_config)) as *mut cam_isp_port_hfr_config)).wrapping_offset(((0 as i32)) as isize))).subsample_period)) as *const u32)).wrapping_add((((1 as i32)) as u32)));
                        break '__kf_loop_2;
                    }
                    { let __old = blob_ptr; let __nv = __old.wrapping_offset(({ let __a: u64 = ((blob_block_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); blob_ptr = __nv; __nv };
                }
            }
        }
    }
}

// source line 10711
unsafe extern "C" fn __cam_isp_notify_immunesystem_event(mut error_type: u32, mut error_code: u32, mut error_request_id: u64, mut ctx: *mut cam_context) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut req_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    (req_msg).session_hdl = (*(ctx)).session_hdl;
    (((req_msg).u).err_msg).device_hdl = (*(ctx)).dev_hdl;
    (((req_msg).u).err_msg).error_type = error_type;
    (((req_msg).u).err_msg).link_hdl = (*(ctx)).link_hdl;
    (((req_msg).u).err_msg).request_id = ((error_request_id) as u32);
    (((req_msg).u).err_msg).resource_size = (0 as u32);
    (((req_msg).u).err_msg).error_code = error_code;
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"__cam_isp_notify_immunesystem_event\0".as_ptr()) as *const u8), (10728 as i32), ((b"[IMMUNESYS] MQS event [type: %u code: %u] for req: %llu in ctx: %u on link: 0x%x notified\0".as_ptr()) as *const u8), error_type, error_code, error_request_id, (*(ctx)).ctx_id, (*(ctx)).link_hdl);
 };
    rc = cam_req_mgr_notify_message((((&raw mut (req_msg))) as *mut cam_req_mgr_message), (((1 as i32)) as u32), (((134217735 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"__cam_isp_notify_immunesystem_event\0".as_ptr()) as *const u8), (10736 as i32), ((b"[IMMUNESYS] Notifying MQS event error [type: %u code: %u] failed for req id:%llu in ctx %u on link: 0x%x\0".as_ptr()) as *const u8), error_request_id, (*(ctx)).ctx_id);
 };
    }
    return rc;
}

