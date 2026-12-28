/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_isp_context */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/videodev2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_packet_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_core/cam_context_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/cam_isp_context.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/cam_ife_hw_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_subdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_dump_util.h"

s64 __kabi_wrap_camera_c0_ktime_us_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_us_delta)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_list_rotate_left(struct list_head * __kf_p0) {
    (list_rotate_left)(__kf_p0);
}

void __kabi_wrap_camera_c0_t77_trace_cam_apply_req(const char * __kf_p0, uint32_t __kf_p1, uint64_t __kf_p2, int32_t __kf_p3) {
    (trace_cam_apply_req)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c0_t77_trace_cam_buf_done(const char * __kf_p0, struct cam_context * __kf_p1, struct cam_ctx_request * __kf_p2) {
    (trace_cam_buf_done)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_t77_trace_cam_context_state(const char * __kf_p0, struct cam_context * __kf_p1) {
    (trace_cam_context_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_t77_trace_cam_delay_detect(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint32_t __kf_p3, int32_t __kf_p4, int32_t __kf_p5, int __kf_p6) {
    (trace_cam_delay_detect)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_camera_c0_t77_trace_cam_isp_activated_irq(struct cam_context * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, uint64_t __kf_p3) {
    (trace_cam_isp_activated_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_camera_c0_t77_trace_cam_log_event(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    (trace_cam_log_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_camera_c0_cam_isp_context_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"drivers/cam_isp/cam_isp_context.c\"; .popsection; .long 14472b - .; .short 2326; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_camera_c0_cam_isp_context_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"drivers/cam_isp/cam_isp_context.c\"; .popsection; .long 14472b - .; .short 2442; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU cam_isp_context | 8 static-inline wrappers | 2 asm helpers | tracepoints=false */
