/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_snapshot */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/panic_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/utsname.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_cp_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_snapshot.h"

void __kabi_wrap_msm_kgsl___raw_writel(u32 __kf_p0, volatile void * __kf_p1) {
    (__raw_writel)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_kgsl_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_kgsl_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_msm_kgsl_kgsl_addr_range_overlap(uint64_t __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2, uint64_t __kf_p3) {
    return (kgsl_addr_range_overlap)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_msm_kgsl_kgsl_memdesc_map(struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_map)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_memdesc_unmap(struct kgsl_memdesc * __kf_p0) {
    (kgsl_memdesc_unmap)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_regread(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int * __kf_p2) {
    (kgsl_regread)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_kgsl_kgsl_state_is_awake(struct kgsl_device * __kf_p0) {
    return (kgsl_state_is_awake)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t12_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_55(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 567; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_56(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 646; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_57(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 721; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_58(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 1104; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_59(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 1138; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_60(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 1139; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_snapshot_61(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_snapshot.c\"; .popsection; .long 14472b - .; .short 1303; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_snapshot | 10 static-inline wrappers | 7 asm helpers | tracepoints=false */
