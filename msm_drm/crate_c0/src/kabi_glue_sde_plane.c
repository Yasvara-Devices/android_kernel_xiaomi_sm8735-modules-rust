/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_plane */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/sde_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/msm_drm_pp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_blend.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_prop.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_catalog_format.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vbif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_plane.h"

bool __kabi_wrap_msm_drm_c0_dma_fence_is_signaled(struct dma_fence * __kf_p0) {
    return (dma_fence_is_signaled)(__kf_p0);
}

struct drm_plane_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_old_plane_state(const struct drm_atomic_commit * __kf_p0, struct drm_plane * __kf_p1) {
    return (drm_atomic_get_old_plane_state)(__kf_p0, __kf_p1);
}

struct drm_plane * __kabi_wrap_msm_drm_c0_drm_plane_find(struct drm_device * __kf_p0, struct drm_file * __kf_p1, uint32_t __kf_p2) {
    return (drm_plane_find)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c0_drm_plane_helper_add(struct drm_plane * __kf_p0, const struct drm_plane_helper_funcs * __kf_p1) {
    (drm_plane_helper_add)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_drm_c0_drm_plane_index(const struct drm_plane * __kf_p0) {
    return (drm_plane_index)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_sde_crtc_get_line_time(struct drm_crtc * __kf_p0) {
    return (sde_crtc_get_line_time)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_is_rt_client(struct drm_crtc * __kf_p0, struct drm_crtc_state * __kf_p1) {
    return (sde_crtc_is_rt_client)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t47_trace_sde_perf_set_qos_luts(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u64 __kf_p5) {
    (trace_sde_perf_set_qos_luts)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_asm_msm_drm_c0_sde_plane_21(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_plane.c\"; .popsection; .long 14472b - .; .short 4056; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU sde_plane | 8 static-inline wrappers | 1 asm helpers | tracepoints=false */
