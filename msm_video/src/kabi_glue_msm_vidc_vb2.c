/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_vb2 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_vb2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vdec.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_venc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"

bool __kabi_wrap_msm_video_is_any_meta_tx_inp_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_any_meta_tx_inp_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_any_meta_tx_out_enabled(struct msm_vidc_inst * __kf_p0) {
    return (is_any_meta_tx_out_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_output_buffer(enum msm_vidc_buffer_type __kf_p0) {
    return (is_output_buffer)(__kf_p0);
}

u64 __kabi_wrap_msm_video_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

int __kabi_wrap_msm_video_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_video_vb2_get_drv_priv(struct vb2_queue * __kf_p0) {
    return (vb2_get_drv_priv)(__kf_p0);
}

void __kabi_asm_msm_video_msm_vidc_vb2_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/msm_vidc_vb2.c\"; .popsection; .long 14472b - .; .short 218; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_vidc_vb2 | 6 static-inline wrappers | 1 asm helpers | tracepoints=false */
