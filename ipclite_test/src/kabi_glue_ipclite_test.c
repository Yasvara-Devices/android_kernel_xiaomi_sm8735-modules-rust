/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipclite_test::ipclite_test */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/jiffies.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/test/ipclite_test.h"

unsigned int __kabi_wrap_ipclite_test___ffs(unsigned long __kf_p0) {
    return (__ffs)(__kf_p0);
}

void * __kabi_wrap_ipclite_test__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_ipclite_test__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_ipclite_test_hweight_long(unsigned long __kf_p0) {
    return (hweight_long)(__kf_p0);
}

bool __kabi_wrap_ipclite_test_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_ipclite_test_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_ipclite_test_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipclite_test_sysfs_remove_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    (sysfs_remove_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipclite_test_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

/* TU ipclite_test | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
