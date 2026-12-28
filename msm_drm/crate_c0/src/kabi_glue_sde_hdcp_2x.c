/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_hdcp_2x */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kfifo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_hdcp_2x.h"

int __kabi_wrap_msm_drm_c0_atomic_cmpxchg(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_drm_c0_atomic_xchg(atomic_t * __kf_p0, int __kf_p1) {
    return (atomic_xchg)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_msm_drm_c0_hdcp_transport_cmd_to_str(enum hdcp_transport_wakeup_cmd __kf_p0) {
    return (hdcp_transport_cmd_to_str)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t3_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU sde_hdcp_2x | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
