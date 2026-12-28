/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_mmu */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"

void __kabi_wrap_msm_kgsl_atomic_and(int __kf_p0, atomic_t * __kf_p1) {
    (atomic_and)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_atomic_long_set(atomic_long_t * __kf_p0, long __kf_p1) {
    (atomic_long_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_memdesc_is_global(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_is_global)(__kf_p0);
}

u64 __kabi_wrap_msm_kgsl_kgsl_mmu_pagetable_get_ttbr0(struct kgsl_pagetable * __kf_p0) {
    return (kgsl_mmu_pagetable_get_ttbr0)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_schedule_work(struct work_struct * __kf_p0) {
    (kgsl_schedule_work)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

dma_addr_t __kabi_wrap_msm_kgsl_sg_phys(struct scatterlist * __kf_p0) {
    return (sg_phys)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t7_trace_gpu_mem_total(uint32_t __kf_p0, uint32_t __kf_p1, uint64_t __kf_p2) {
    (trace_gpu_mem_total)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_kgsl_mmu_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_mmu.c\"; .popsection; .long 14472b - .; .short 23; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_mmu_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_mmu.c\"; .popsection; .long 14472b - .; .short 557; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_mmu | 8 static-inline wrappers | 2 asm helpers | tracepoints=false */
