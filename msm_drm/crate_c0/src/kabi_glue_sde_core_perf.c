/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_core_perf */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/linux/sde_rsc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/crm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_prop.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"

enum sde_rsc_state __kabi_wrap_msm_drm_c0_get_sde_rsc_current_state(int __kf_p0) {
    return (get_sde_rsc_current_state)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_is_sde_rsc_available(int __kf_p0) {
    return (is_sde_rsc_available)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_kstrtoul(const char * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (kstrtoul)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_is_enabled(struct drm_crtc * __kf_p0) {
    return (sde_crtc_is_enabled)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_rsc_client_trigger_vote(struct sde_rsc_client * __kf_p0, bool __kf_p1) {
    return (sde_rsc_client_trigger_vote)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_sde_rsc_client_vote(struct sde_rsc_client * __kf_p0, u32 __kf_p1, u64 __kf_p2, u64 __kf_p3) {
    return (sde_rsc_client_vote)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_drm_c0_t43_trace_sde_cmd_release_bw(u32 __kf_p0) {
    (trace_sde_cmd_release_bw)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t43_trace_sde_perf_calc_crtc(u32 __kf_p0, u64 __kf_p1, u64 __kf_p2, u64 __kf_p3, u64 __kf_p4, u64 __kf_p5, u64 __kf_p6, u32 __kf_p7) {
    (trace_sde_perf_calc_crtc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_msm_drm_c0_t43_trace_sde_perf_crtc_update(u32 __kf_p0, u64 __kf_p1, u64 __kf_p2, u64 __kf_p3, u64 __kf_p4, u64 __kf_p5, u64 __kf_p6, u32 __kf_p7, bool __kf_p8, u32 __kf_p9, u32 __kf_p10, int __kf_p11) {
    (trace_sde_perf_crtc_update)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9, __kf_p10, __kf_p11);
}

/* TU sde_core_perf | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
