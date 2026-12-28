/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_irq */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irqdomain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"

int __kabi_wrap_msm_drm_c0_fls(unsigned int __kf_p0) {
    return (fls)(__kf_p0);
}

unsigned int __kabi_wrap_msm_drm_c0_irq_find_mapping(struct irq_domain * __kf_p0, irq_hw_number_t __kf_p1) {
    return (irq_find_mapping)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_irq_set_status_flags(unsigned int __kf_p0, unsigned long __kf_p1) {
    (irq_set_status_flags)(__kf_p0, __kf_p1);
}

/* TU sde_irq | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
