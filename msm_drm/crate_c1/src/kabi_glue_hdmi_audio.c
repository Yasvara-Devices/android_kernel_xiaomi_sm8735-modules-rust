/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::hdmi_audio */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/msm_ext_display/include/msm_ext_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gcd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_audio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_edid_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_regs.h"

void __kabi_wrap_msm_drm_c1_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_drm_c1_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_drm_debug_enabled_raw(enum drm_debug_category __kf_p0) {
    return (drm_debug_enabled_raw)(__kf_p0);
}

struct task_struct * __kabi_wrap_msm_drm_c1_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_msm_drm_c1_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_msm_drm_c1_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_drm_c1_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_drm_c1_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

struct delayed_work * __kabi_wrap_msm_drm_c1_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_t2_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU hdmi_audio | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
