/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_drm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_state_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_mst_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"

struct drm_connector_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_new_connector_state(const struct drm_atomic_commit * __kf_p0, struct drm_connector * __kf_p1) {
    return (drm_atomic_get_new_connector_state)(__kf_p0, __kf_p1);
}

struct drm_connector_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_old_connector_state(const struct drm_atomic_commit * __kf_p0, struct drm_connector * __kf_p1) {
    return (drm_atomic_get_old_connector_state)(__kf_p0, __kf_p1);
}

/* TU dp_drm | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
