/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_gem */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/spinlock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/shmem_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_dbg.h"

void * __kabi_wrap_msm_drm_c1_ERR_CAST(const void * __kf_p0) {
    return (ERR_CAST)(__kf_p0);
}

void * __kabi_wrap_msm_drm_c1__kvmalloc_array_node_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, int __kf_p3, kmalloc_token_t __kf_p4) {
    return (_kvmalloc_array_node_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_msm_drm_c1_align_pitch(int __kf_p0, int __kf_p1) {
    return (align_pitch)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_dev_is_dma_coherent(struct device * __kf_p0) {
    return (dev_is_dma_coherent)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_dma_sync_sg_for_device(struct device * __kf_p0, struct scatterlist * __kf_p1, int __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_sg_for_device)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_drm_c1_drm_mm_insert_node(struct drm_mm * __kf_p0, struct drm_mm_node * __kf_p1, u64 __kf_p2) {
    return (drm_mm_insert_node)(__kf_p0, __kf_p1, __kf_p2);
}

__u64 __kabi_wrap_msm_drm_c1_drm_vma_node_offset_addr(struct drm_vma_offset_node * __kf_p0) {
    return (drm_vma_node_offset_addr)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_is_active(struct msm_gem_object * __kf_p0) {
    return (is_active)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_is_vunmapable(struct msm_gem_object * __kf_p0) {
    return (is_vunmapable)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_mapping_set_gfp_mask(struct address_space * __kf_p0, gfp_t __kf_p1) {
    (mapping_set_gfp_mask)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_drm_c1_timeout_to_jiffies(const ktime_t * __kf_p0) {
    return (timeout_to_jiffies)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_vm_flags_mod(struct vm_area_struct * __kf_p0, vm_flags_t __kf_p1, vm_flags_t __kf_p2) {
    (vm_flags_mod)(__kf_p0, __kf_p1, __kf_p2);
}

vm_fault_t __kabi_wrap_msm_drm_c1_vmf_error(int __kf_p0) {
    return (vmf_error)(__kf_p0);
}

void __kabi_asm_msm_drm_c1_msm_gem_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 182; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 298; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 332; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 385; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 405; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 431; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 455; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 592; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 611; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 729; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_17(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 802; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_18(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 816; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_19(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 837; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_20(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 839; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_21(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 918; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_22(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem.c\"; .popsection; .long 14472b - .; .short 1095; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_gem | 13 static-inline wrappers | 16 asm helpers | tracepoints=false */
