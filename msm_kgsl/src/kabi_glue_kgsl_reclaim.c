/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_reclaim */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/shmem_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_reclaim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

unsigned long __kabi_wrap_msm_kgsl__compound_head(const struct page * __kf_p0) {
    return (_compound_head)(__kf_p0);
}

unsigned int __kabi_wrap_msm_kgsl_folio_batch_add(struct folio_batch * __kf_p0, struct folio * __kf_p1) {
    return (folio_batch_add)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_kgsl_folio_batch_count(const struct folio_batch * __kf_p0) {
    return (folio_batch_count)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_folio_batch_init(struct folio_batch * __kf_p0) {
    (folio_batch_init)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_mapping_clear_unevictable(struct address_space * __kf_p0) {
    (mapping_clear_unevictable)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t19_trace_kgsl_reclaim_memdesc(struct kgsl_mem_entry * __kf_p0, bool __kf_p1) {
    (trace_kgsl_reclaim_memdesc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t19_trace_kgsl_reclaim_process(struct kgsl_process_private * __kf_p0, u32 __kf_p1, bool __kf_p2) {
    (trace_kgsl_reclaim_process)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_kgsl_reclaim_73(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_reclaim.c\"; .popsection; .long 14472b - .; .short 275; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_reclaim | 7 static-inline wrappers | 1 asm helpers | tracepoints=false */
