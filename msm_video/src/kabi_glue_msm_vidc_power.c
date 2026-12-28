/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::msm_vidc_power */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_events.h"

size_t __kabi_wrap_msm_video_fp_frac(size_t __kf_p0) {
    return (fp_frac)(__kf_p0);
}

size_t __kabi_wrap_msm_video_fp_frac_base(void) {
    return (fp_frac_base)();
}

size_t __kabi_wrap_msm_video_fp_int(size_t __kf_p0) {
    return (fp_int)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_active_session(u64 __kf_p0, u64 __kf_p1) {
    return (is_active_session)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_video_t25_trace_msm_vidc_perf_power_scale(struct msm_vidc_inst * __kf_p0, u64 __kf_p1, u64 __kf_p2, u64 __kf_p3) {
    (trace_msm_vidc_perf_power_scale)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_video_msm_vidc_power_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/msm_vidc_power.c\"; .popsection; .long 14472b - .; .short 50; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_vidc_power | 5 static-inline wrappers | 1 asm helpers | tracepoints=false */
