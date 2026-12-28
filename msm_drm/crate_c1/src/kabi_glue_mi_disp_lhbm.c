/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::mi_disp_lhbm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mutex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vm.h"

int __kabi_wrap_msm_drm_c1_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

struct sde_kms * __kabi_wrap_msm_drm_c1_dsi_display_get_kms(struct dsi_display * __kf_p0) {
    return (dsi_display_get_kms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_sde_kms_is_suspend_blocked(struct drm_device * __kf_p0) {
    return (sde_kms_is_suspend_blocked)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_sde_vm_lock(struct sde_kms * __kf_p0) {
    (sde_vm_lock)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_sde_vm_owns_hw(struct sde_kms * __kf_p0) {
    return (sde_vm_owns_hw)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_sde_vm_unlock(struct sde_kms * __kf_p0) {
    (sde_vm_unlock)(__kf_p0);
}

/* TU mi_disp_lhbm | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
