/* Auto-generated per-TU Layer-2 Kernel ABI C glue: camera_c0::cam_req_mgr_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_mem_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_cpas/include/cam_cpas_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/camera-kernel/drivers/cam_utils/cam_dump_util.h"

void __kabi_wrap_camera_c0_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_camera_c0___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_camera_c0__kvmalloc_array_node_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, int __kf_p3, kmalloc_token_t __kf_p4) {
    return (_kvmalloc_array_node_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_camera_c0_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_camera_c0_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_camera_c0_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_camera_c0_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_ktime_get_clocktai_ts64(struct timespec64 * __kf_p0) {
    (ktime_get_clocktai_ts64)(__kf_p0);
}

void __kabi_wrap_camera_c0_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_camera_c0_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_camera_c0_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_camera_c0_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_camera_c0_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_camera_c0_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_camera_c0_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_camera_c0_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

raw_spinlock_t * __kabi_wrap_camera_c0_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_wrap_camera_c0_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_camera_c0_t0_trace_cam_delay_detect(const char * __kf_p0, const char * __kf_p1, uint64_t __kf_p2, uint32_t __kf_p3, int32_t __kf_p4, int32_t __kf_p5, int __kf_p6) {
    (trace_cam_delay_detect)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_camera_c0_t0_trace_cam_flush_req(struct cam_req_mgr_core_link * __kf_p0, struct cam_req_mgr_flush_info * __kf_p1) {
    (trace_cam_flush_req)(__kf_p0, __kf_p1);
}

void __kabi_wrap_camera_c0_t0_trace_cam_req_mgr_add_req(struct cam_req_mgr_core_link * __kf_p0, int __kf_p1, struct cam_req_mgr_add_request * __kf_p2, struct cam_req_mgr_req_tbl * __kf_p3, struct cam_req_mgr_connected_device * __kf_p4) {
    (trace_cam_req_mgr_add_req)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_camera_c0_t0_trace_cam_req_mgr_apply_request(struct cam_req_mgr_core_link * __kf_p0, struct cam_req_mgr_apply_request * __kf_p1, struct cam_req_mgr_connected_device * __kf_p2) {
    (trace_cam_req_mgr_apply_request)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_camera_c0_t0_trace_cam_req_mgr_connect_device(struct cam_req_mgr_core_link * __kf_p0, struct cam_req_mgr_device_info * __kf_p1) {
    (trace_cam_req_mgr_connect_device)(__kf_p0, __kf_p1);
}

/* TU cam_req_mgr_core | 25 static-inline wrappers | 0 asm helpers | tracepoints=false */
