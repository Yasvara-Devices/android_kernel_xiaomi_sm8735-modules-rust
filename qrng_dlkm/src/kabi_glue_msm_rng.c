/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qrng_dlkm::msm_rng */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hw_random.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/uapi/linux/qrng.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cdev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/internal/rng.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

void __kabi_wrap_qrng_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qrng_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qrng_dlkm_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_qrng_dlkm_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

void * __kabi_wrap_qrng_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

struct task_struct * __kabi_wrap_qrng_dlkm_get_current(void) {
    return (get_current)();
}

bool __kabi_wrap_qrng_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void * __kabi_wrap_qrng_dlkm_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_qrng_dlkm_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_qrng_dlkm_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

int __kabi_wrap_qrng_dlkm_register_chrdev(unsigned int __kf_p0, const char * __kf_p1, const struct file_operations * __kf_p2) {
    return (register_chrdev)(__kf_p0, __kf_p1, __kf_p2);
}

resource_size_t __kabi_wrap_qrng_dlkm_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

int __kabi_wrap_qrng_dlkm_signal_pending(struct task_struct * __kf_p0) {
    return (signal_pending)(__kf_p0);
}

void __kabi_wrap_qrng_dlkm_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_qrng_dlkm_unregister_chrdev(unsigned int __kf_p0, const char * __kf_p1) {
    (unregister_chrdev)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qrng_dlkm_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

/* TU msm_rng | 16 static-inline wrappers | 0 asm helpers | tracepoints=false */
