/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_drv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_vblank.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_auth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_probe_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_wb.h"

void __kabi_wrap_msm_drm_c1_component_match_add(struct device * __kf_p0, struct component_match ** __kf_p1, int (*__kf_p2)(struct device *, void *), void * __kf_p3) {
    (component_match_add)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_msm_drm_c1_drm_core_check_feature(const struct drm_device * __kf_p0, enum drm_driver_feature __kf_p1) {
    return (drm_core_check_feature)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_drm_framebuffer_put(struct drm_framebuffer * __kf_p0) {
    (drm_framebuffer_put)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_drm_mode_config_init(struct drm_device * __kf_p0) {
    return (drm_mode_config_init)(__kf_p0);
}

ktime_t __kabi_wrap_msm_drm_c1_ktime_add_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_ms)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c1_ktime_compare(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_compare)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_msm_drm_c1_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

struct msm_kms * __kabi_wrap_msm_drm_c1_mdp4_kms_init(struct drm_device * __kf_p0) {
    return (mdp4_kms_init)(__kf_p0);
}

struct msm_kms * __kabi_wrap_msm_drm_c1_mdp5_kms_init(struct drm_device * __kf_p0) {
    return (mdp5_kms_init)(__kf_p0);
}

unsigned long __kabi_wrap_msm_drm_c1_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_msm_dsi_register(void) {
    (msm_dsi_register)();
}

void __kabi_wrap_msm_drm_c1_msm_dsi_unregister(void) {
    (msm_dsi_unregister)();
}

void __kabi_wrap_msm_drm_c1_msm_edp_register(void) {
    (msm_edp_register)();
}

void __kabi_wrap_msm_drm_c1_msm_edp_unregister(void) {
    (msm_edp_unregister)();
}

void __kabi_wrap_msm_drm_c1_msm_lease_drm_register(void) {
    (msm_lease_drm_register)();
}

void __kabi_wrap_msm_drm_c1_msm_lease_drm_unregister(void) {
    (msm_lease_drm_unregister)();
}

void __kabi_wrap_msm_drm_c1_msm_mdss_destroy(struct drm_device * __kf_p0) {
    (msm_mdss_destroy)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_msm_mdss_disable(struct msm_mdss * __kf_p0) {
    return (msm_mdss_disable)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_msm_mdss_enable(struct msm_mdss * __kf_p0) {
    return (msm_mdss_enable)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_msm_mdss_init(struct drm_device * __kf_p0) {
    return (msm_mdss_init)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_of_node_check_flag(const struct device_node * __kf_p0, unsigned long __kf_p1) {
    return (of_node_check_flag)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c1_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c1_readl(const volatile void * __kf_p0) {
    return (readl)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

resource_size_t __kabi_wrap_msm_drm_c1_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_sde_rotator_register(void) {
    (sde_rotator_register)();
}

void __kabi_wrap_msm_drm_c1_sde_rotator_smmu_driver_register(void) {
    (sde_rotator_smmu_driver_register)();
}

void __kabi_wrap_msm_drm_c1_sde_rotator_smmu_driver_unregister(void) {
    (sde_rotator_smmu_driver_unregister)();
}

void __kabi_wrap_msm_drm_c1_sde_rotator_unregister(void) {
    (sde_rotator_unregister)();
}

void __kabi_wrap_msm_drm_c1_sde_rsc_register(void) {
    (sde_rsc_register)();
}

void __kabi_wrap_msm_drm_c1_sde_rsc_rpmh_register(void) {
    (sde_rsc_rpmh_register)();
}

void __kabi_wrap_msm_drm_c1_sde_rsc_unregister(void) {
    (sde_rsc_unregister)();
}

void __kabi_wrap_msm_drm_c1_sde_shd_register(void) {
    (sde_shd_register)();
}

void __kabi_wrap_msm_drm_c1_sde_shd_unregister(void) {
    (sde_shd_unregister)();
}

void __kabi_wrap_msm_drm_c1_writel(u32 __kf_p0, volatile void * __kf_p1) {
    (writel)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_drm_c1_msm_drv_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_drv.c\"; .popsection; .long 14472b - .; .short 387; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_drv_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_drv.c\"; .popsection; .long 14472b - .; .short 397; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_drv_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_drv.c\"; .popsection; .long 14472b - .; .short 407; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_drv | 39 static-inline wrappers | 3 asm helpers | tracepoints=false */
