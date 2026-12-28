/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_hdcp_1x */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/stat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/linux/msm_hdcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/display/drm_dp_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_hdcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_reg.h"

void __kabi_wrap_msm_drm_c0_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_cpu_relax(void) {
    (cpu_relax)();
}

ktime_t __kabi_wrap_msm_drm_c0_ktime_add_us(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_us)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_ktime_compare(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_compare)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_drm_c0_readl(const volatile void * __kf_p0) {
    return (readl)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c0_sde_hdcp_state_name(enum sde_hdcp_state __kf_p0) {
    return (sde_hdcp_state_name)(__kf_p0);
}

struct delayed_work * __kabi_wrap_msm_drm_c0_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t2_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU sde_hdcp_1x | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
