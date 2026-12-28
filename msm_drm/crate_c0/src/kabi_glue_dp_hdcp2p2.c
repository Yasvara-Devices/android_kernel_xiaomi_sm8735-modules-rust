/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_hdcp2p2 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/stat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/linux/msm_hdcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kfifo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/display/drm_dp_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_hdcp_2x.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"

unsigned int __kabi_wrap_msm_drm_c0___kfifo_uint_must_check_helper(unsigned int __kf_p0) {
    return (__kfifo_uint_must_check_helper)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_drm_c0__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_drm_c0_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_drm_debug_enabled_raw(enum drm_debug_category __kf_p0) {
    return (drm_debug_enabled_raw)(__kf_p0);
}

struct task_struct * __kabi_wrap_msm_drm_c0_get_current(void) {
    return (get_current)();
}

s64 __kabi_wrap_msm_drm_c0_ktime_ms_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_ms_delta)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_msm_drm_c0_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c0_sde_hdcp_2x_cmd_to_str(enum sde_hdcp_2x_wakeup_cmd __kf_p0) {
    return (sde_hdcp_2x_cmd_to_str)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

/* TU dp_hdcp2p2 | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
