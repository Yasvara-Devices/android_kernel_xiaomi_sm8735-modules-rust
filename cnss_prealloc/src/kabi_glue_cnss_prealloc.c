/* Auto-generated per-TU Layer-2 Kernel ABI C glue: cnss_prealloc::cnss_prealloc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mempool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kallsyms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/cnss_utils/cnss_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/inc/cnss_prealloc.h"

void * __kabi_wrap_cnss_prealloc__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_cnss_prealloc_arch_irqs_disabled_flags(unsigned long __kf_p0) {
    return (arch_irqs_disabled_flags)(__kf_p0);
}

unsigned long __kabi_wrap_cnss_prealloc_arch_local_save_flags(void) {
    return (arch_local_save_flags)();
}

struct task_struct * __kabi_wrap_cnss_prealloc_get_current(void) {
    return (get_current)();
}

struct kmem_cache * __kabi_wrap_cnss_prealloc_kmem_cache_create_usercopy(const char * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, slab_flags_t __kf_p3, unsigned int __kf_p4, unsigned int __kf_p5, void (*__kf_p6)(void *)) {
    return (kmem_cache_create_usercopy)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_cnss_prealloc_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

int __kabi_wrap_cnss_prealloc_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_cnss_prealloc_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_cnss_prealloc_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

int __kabi_wrap_cnss_prealloc_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_cnss_prealloc_sysfs_remove_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    (sysfs_remove_file)(__kf_p0, __kf_p1);
}

void __kabi_asm_cnss_prealloc_cnss_prealloc_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss_prealloc/cnss_prealloc.c\"; .popsection; .long 14472b - .; .short 666; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss_prealloc_cnss_prealloc_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss_prealloc/cnss_prealloc.c\"; .popsection; .long 14472b - .; .short 1037; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_cnss_prealloc_cnss_prealloc_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"cnss_prealloc/cnss_prealloc.c\"; .popsection; .long 14472b - .; .short 1046; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU cnss_prealloc | 11 static-inline wrappers | 3 asm helpers | tracepoints=false */
