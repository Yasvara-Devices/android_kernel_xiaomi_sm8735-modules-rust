/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::cvp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_res_parse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_clocks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_dsp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/vm/cvp_vm.h"

void __kabi_wrap_msm_eva_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_msm_eva_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_msm_eva___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_eva__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_eva_atomic64_set(atomic64_t * __kf_p0, s64 __kf_p1) {
    (atomic64_set)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_eva_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_msm_eva_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_msm_eva_get_current(void) {
    return (get_current)();
}

char * __kabi_wrap_msm_eva_get_debug_level_str(int __kf_p0) {
    return (get_debug_level_str)(__kf_p0);
}

void __kabi_wrap_msm_eva_idr_init(struct idr * __kf_p0) {
    (idr_init)(__kf_p0);
}

int __kabi_wrap_msm_eva_kstrtoul(const char * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (kstrtoul)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_eva_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_msm_eva_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

void __kabi_wrap_msm_eva_poll_wait(struct file * __kf_p0, wait_queue_head_t * __kf_p1, poll_table * __kf_p2) {
    (poll_wait)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_eva_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_msm_eva_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_wrap_msm_eva_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_msm_eva_cvp_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/cvp.c\"; .popsection; .long 14472b - .; .short 464; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU cvp | 18 static-inline wrappers | 1 asm helpers | tracepoints=false */
