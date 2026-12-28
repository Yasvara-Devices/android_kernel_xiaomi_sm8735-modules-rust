/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_req_mgr_workq */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_workq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr_api.h"

void __kabi_wrap_camera_c0___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_atomic_add(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_atomic_sub(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_sub)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_camera_c0_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

/* TU cam_req_mgr_workq | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
