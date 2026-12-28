/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_tasklet_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/hw_utils/include/cam_tasklet_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

void __kabi_wrap_camera_c0_tasklet_disable(struct tasklet_struct * __kf_p0) {
    (tasklet_disable)(__kf_p0);
}

void __kabi_wrap_camera_c0_tasklet_enable(struct tasklet_struct * __kf_p0) {
    (tasklet_enable)(__kf_p0);
}

void __kabi_wrap_camera_c0_tasklet_hi_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_hi_schedule)(__kf_p0);
}

/* TU cam_tasklet_util | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
