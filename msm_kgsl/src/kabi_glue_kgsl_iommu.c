/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_iommu */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/bitfield.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/scatterlist.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-iommu-util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-io-pgtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

unsigned int __kabi_wrap_msm_kgsl___ffs(unsigned long __kf_p0) {
    return (__ffs)(__kf_p0);
}

unsigned int __kabi_wrap_msm_kgsl___fls(unsigned long __kf_p0) {
    return (__fls)(__kf_p0);
}

unsigned long __kabi_wrap_msm_kgsl_bitmap_find_next_zero_area(unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2, unsigned int __kf_p3, unsigned long __kf_p4) {
    return (bitmap_find_next_zero_area)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_bitmap_set(unsigned long * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (bitmap_set)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_msm_kgsl_devm_kcalloc(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kcalloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_iommu_flush_iotlb_all(struct iommu_domain * __kf_p0) {
    (iommu_flush_iotlb_all)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_of_dma_configure(struct device * __kf_p0, struct device_node * __kf_p1, bool __kf_p2) {
    return (of_dma_configure)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_kgsl_pm_runtime_enabled(struct device * __kf_p0) {
    return (pm_runtime_enabled)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_ratelimit_default_init(struct ratelimit_state * __kf_p0) {
    (ratelimit_default_init)(__kf_p0);
}

struct rb_node * __kabi_wrap_msm_kgsl_rb_last(const struct rb_root * __kf_p0) {
    return (rb_last)(__kf_p0);
}

u64 __kabi_wrap_msm_kgsl_readq_relaxed(const volatile void * __kf_p0) {
    return (readq_relaxed)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t74_trace_kgsl_mmu_pagefault(struct kgsl_device * __kf_p0, unsigned long __kf_p1, unsigned int __kf_p2, const char * __kf_p3, const char * __kf_p4) {
    (trace_kgsl_mmu_pagefault)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_asm_msm_kgsl_kgsl_iommu_159(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 412; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_160(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 459; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_161(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 463; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_162(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 805; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_163(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 847; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_164(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 1326; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_165(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 1346; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_166(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 1349; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_167(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 1351; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_168(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 2088; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_169(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 2130; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_170(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 2307; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_171(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 2444; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_iommu_172(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_iommu.c\"; .popsection; .long 14472b - .; .short 3037; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_iommu | 12 static-inline wrappers | 14 asm helpers | tracepoints=false */
