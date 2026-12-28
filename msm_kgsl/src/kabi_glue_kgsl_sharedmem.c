/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_sharedmem */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/arch/arm64/include/asm/cacheflush.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/highmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/shmem_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_reclaim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/trace/hooks/mm.h"

struct shmem_inode_info * __kabi_wrap_msm_kgsl_SHMEM_I(struct inode * __kf_p0) {
    return (SHMEM_I)(__kf_p0);
}

vma_flags_t __kabi_wrap_msm_kgsl___mk_vma_flags(vma_flags_t __kf_p0, size_t __kf_p1, const vma_flag_t * __kf_p2) {
    return (__mk_vma_flags)(__kf_p0, __kf_p1, __kf_p2);
}

struct page * __kabi_wrap_msm_kgsl_alloc_pages_noprof(gfp_t __kf_p0, unsigned int __kf_p1) {
    return (alloc_pages_noprof)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_clear_highpage(struct page * __kf_p0) {
    (clear_highpage)(__kf_p0);
}

unsigned int __kabi_wrap_msm_kgsl_compound_order(const struct page * __kf_p0) {
    return (compound_order)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_dma_sync_sg_for_cpu(struct device * __kf_p0, struct scatterlist * __kf_p1, int __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_sg_for_cpu)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_dma_sync_sg_for_device(struct device * __kf_p0, struct scatterlist * __kf_p1, int __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_sg_for_device)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_kgsl_fatal_signal_pending(struct task_struct * __kf_p0) {
    return (fatal_signal_pending)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_get_order(unsigned long __kf_p0) {
    return (get_order)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_get_page(struct page * __kf_p0) {
    (get_page)(__kf_p0);
}

u32 __kabi_wrap_msm_kgsl_kgsl_get_page_size(size_t __kf_p0, unsigned int __kf_p1) {
    return (kgsl_get_page_size)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_memdesc_is_reclaimed(const struct kgsl_memdesc * __kf_p0) {
    return (kgsl_memdesc_is_reclaimed)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_kgsl_mmu_is_perprocess(struct kgsl_mmu * __kf_p0) {
    return (kgsl_mmu_is_perprocess)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_list_replace_init(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_replace_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_mapping_set_unevictable(struct address_space * __kf_p0) {
    (mapping_set_unevictable)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_kgsl_register_trace_android_rvh_shmem_get_folio(void (*__kf_p0)(void *, struct shmem_inode_info *, struct folio **, int), void * __kf_p1) {
    return (register_trace_android_rvh_shmem_get_folio)(__kf_p0, __kf_p1);
}

struct page * __kabi_wrap_msm_kgsl_sg_page_iter_page(struct sg_page_iter * __kf_p0) {
    return (sg_page_iter_page)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_sg_set_page(struct scatterlist * __kf_p0, struct page * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (sg_set_page)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

vm_fault_t __kabi_wrap_msm_kgsl_vmf_insert_page(struct vm_area_struct * __kf_p0, unsigned long __kf_p1, struct page * __kf_p2) {
    return (vmf_insert_page)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_35(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 574; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_36(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 659; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_37(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 805; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_38(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 865; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_39(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 868; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_40(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 872; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_41(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 892; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_42(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 895; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_43(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 898; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_44(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 915; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_45(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 918; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_46(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 922; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_47(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 942; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_48(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 945; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_49(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 948; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_50(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 1278; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_51(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 1459; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_52(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 1475; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_53(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 1495; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_sharedmem_54(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_sharedmem.c\"; .popsection; .long 14472b - .; .short 1526; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_sharedmem | 20 static-inline wrappers | 20 asm helpers | tracepoints=false */
