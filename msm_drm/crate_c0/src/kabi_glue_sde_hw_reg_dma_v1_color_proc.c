/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_hw_reg_dma_v1_color_proc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/msm_drm_pp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_reg_dma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_reg_dma_v1_color_proc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_color_proc_common_v4.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_ctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hwio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_lm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"

int __kabi_wrap_msm_drm_c0__sde_hw_rc_get_ajusted_roi(const struct sde_hw_cp_cfg * __kf_p0, const struct sde_rect * __kf_p1, struct sde_rect * __kf_p2) {
    return (_sde_hw_rc_get_ajusted_roi)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_drm_c0__sde_hw_rc_get_enable_bits(enum rc_param_a __kf_p0, enum rc_param_b __kf_p1, enum rc_param_c * __kf_p2, u32 __kf_p3, u32 * __kf_p4) {
    return (_sde_hw_rc_get_enable_bits)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_msm_drm_c0__sde_hw_rc_get_merge_mode(const struct sde_hw_cp_cfg * __kf_p0, u32 * __kf_p1) {
    return (_sde_hw_rc_get_merge_mode)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0__sde_hw_rc_get_param_rb(const struct drm_msm_rc_mask_cfg * __kf_p0, const struct sde_rect * __kf_p1, enum rc_param_r * __kf_p2, enum rc_param_b * __kf_p3) {
    return (_sde_hw_rc_get_param_rb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU sde_hw_reg_dma_v1_color_proc | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
