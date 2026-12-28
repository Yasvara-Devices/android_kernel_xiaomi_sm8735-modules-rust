/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_cpastop_hw */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cpas/cam_cpas_soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cpas/cpas_top/cpastop_v975_100.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cpas/cpas_top/cpastop_v970_110.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cpas/cpas_top/cpastop_v980_100.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_vmrm/cam_vmrm_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

bool __kabi_wrap_camera_c0_atomic_inc_not_zero(atomic_t * __kf_p0) {
    return (atomic_inc_not_zero)(__kf_p0);
}

/* TU cam_cpastop_hw | 1 static-inline wrappers | 0 asm helpers | tracepoints=false */
