/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::msm_cvp_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/jiffies.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/arch/arm64/include/generated/asm/div64.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_clocks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_events.h"

void * __kabi_wrap_msm_eva__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_eva_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_msm_eva_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

int __kabi_wrap_msm_eva_kref_get_unless_zero(struct kref * __kf_p0) {
    return (kref_get_unless_zero)(__kf_p0);
}

int __kabi_wrap_msm_eva_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_eva_kref_read(const struct kref * __kf_p0) {
    return (kref_read)(__kf_p0);
}

int __kabi_wrap_msm_eva_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_eva_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_msm_eva_msm_cvp_handle_hw_error(struct msm_cvp_core * __kf_p0) {
    (msm_cvp_handle_hw_error)(__kf_p0);
}

bool __kabi_wrap_msm_eva_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_msm_eva_show_stats(struct msm_cvp_inst * __kf_p0) {
    (show_stats)(__kf_p0);
}

void __kabi_wrap_msm_eva_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_msm_eva_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_msm_eva_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_eva_t3_trace_tracing_mark_write(int __kf_p0, const char * __kf_p1, bool __kf_p2) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_eva_msm_cvp_common_71(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/msm_cvp_common.c\"; .popsection; .long 14472b - .; .short 146; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_msm_cvp_common_72(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/msm_cvp_common.c\"; .popsection; .long 14472b - .; .short 595; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_msm_cvp_common_73(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/msm_cvp_common.c\"; .popsection; .long 14472b - .; .short 628; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_msm_cvp_common_74(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/msm_cvp_common.c\"; .popsection; .long 14472b - .; .short 728; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_eva_msm_cvp_common_75(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/eva/msm_cvp_common.c\"; .popsection; .long 14472b - .; .short 1305; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_cvp_common | 15 static-inline wrappers | 5 asm helpers | tracepoints=false */
