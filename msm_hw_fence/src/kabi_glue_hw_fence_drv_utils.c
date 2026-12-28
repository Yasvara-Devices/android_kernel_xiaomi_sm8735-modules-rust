/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_hw_fence::hw_fence_drv_utils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gunyah/gh_rm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gunyah/gh_dbl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gh_cpusys_vm_mem_access.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/uapi/linux/sched/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_ipc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_debug.h"

void __kabi_wrap_msm_hw_fence___preempt_count_add(int __kf_p0) {
    (__preempt_count_add)(__kf_p0);
}

bool __kabi_wrap_msm_hw_fence___preempt_count_dec_and_test(void) {
    return (__preempt_count_dec_and_test)();
}

void __kabi_wrap_msm_hw_fence_atomic_or(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_or)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_hw_fence_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

int __kabi_wrap_msm_hw_fence_atomic_xchg(atomic_t * __kf_p0, int __kf_p1) {
    return (atomic_xchg)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_hw_fence_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_msm_hw_fence_gh_cpusys_vm_get_share_mem_info(struct resource * __kf_p0) {
    return (gh_cpusys_vm_get_share_mem_info)(__kf_p0);
}

ktime_t __kabi_wrap_msm_hw_fence_ktime_add_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_ms)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_hw_fence_ktime_compare(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_compare)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_msm_hw_fence_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_hw_fence_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_msm_hw_fence_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_hw_fence_of_property_count_u32_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u32_elems)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_hw_fence_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_msm_hw_fence_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_hw_fence_refcount_dec(refcount_t * __kf_p0) {
    (refcount_dec)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_refcount_inc(refcount_t * __kf_p0) {
    (refcount_inc)(__kf_p0);
}

unsigned int __kabi_wrap_msm_hw_fence_refcount_read(const refcount_t * __kf_p0) {
    return (refcount_read)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_refcount_set(refcount_t * __kf_p0, int __kf_p1) {
    (refcount_set)(__kf_p0, __kf_p1);
}

resource_size_t __kabi_wrap_msm_hw_fence_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

void __kabi_asm_msm_hw_fence_hw_fence_drv_utils_1(void * __kf_in0) {
    __asm__("PRFM PSTL1KEEP, [%x0]\n\t1:\n\tLDAXR W5, [%x0]\n\tCBNZ W5, 1b\n\tLDR W7, =0x1\n\tSTXR W5, W7, [%x0]\n\tCBNZ W5, 1b\n\t" :  : "r"(__kf_in0) : "memory");
}

void __kabi_asm_msm_hw_fence_hw_fence_drv_utils_2(void * __kf_in0) {
    __asm__("2:\n\tLDAXR W5, [%x0]\n\tAND W6, W5, #0xFFFFFFFFFFFFFFFE\n\tSTXR W5, W6, [%x0]\n\tCBNZ W5, 2b\n\t" :  : "r"(__kf_in0) : "memory");
}

void __kabi_asm_msm_hw_fence_hw_fence_drv_utils_3(void * __kf_in0) {
    __asm__("STLR WZR, [%x0]\n\tSEV\n" :  : "r"(__kf_in0) : "memory");
}

/* TU hw_fence_drv_utils | 21 static-inline wrappers | 3 asm helpers | tracepoints=false */
