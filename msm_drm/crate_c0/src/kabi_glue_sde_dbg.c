/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_dbg */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ktime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/list_sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/devcoredump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_catalog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"

int __kabi_wrap_msm_drm_c0_atomic_add_return(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_add_return)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_dev_coredumpm(struct device * __kf_p0, struct module * __kf_p1, void * __kf_p2, size_t __kf_p3, gfp_t __kf_p4, long (*__kf_p5)(char *, long long, unsigned long, void *, unsigned long), void (*__kf_p6)(void *)) {
    (dev_coredumpm)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

struct drm_printer __kabi_wrap_msm_drm_c0_drm_coredump_printer(struct drm_print_iterator * __kf_p0) {
    return (drm_coredump_printer)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

/* TU sde_dbg | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
