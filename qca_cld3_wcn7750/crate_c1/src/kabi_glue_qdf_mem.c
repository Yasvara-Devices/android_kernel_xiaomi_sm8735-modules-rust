/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_mem */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_nbuf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mc_timer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_str.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_talloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"

int __kabi_wrap_qca_cld3_wcn7750_c1___qdf_iommu_domain_get_attr(__qdf_iommu_domain_t * __kf_p0, enum qdf_iommu_attr __kf_p1, void * __kf_p2) {
    return (__qdf_iommu_domain_get_attr)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c1_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dma_sync_single_for_cpu(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_single_for_cpu)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dma_sync_single_for_device(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3) {
    (dma_sync_single_for_device)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ether_addr_copy(u8 * __kf_p0, const u8 * __kf_p1) {
    (ether_addr_copy)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_add(int __kf_p0, qdf_atomic_t * __kf_p1) {
    (qdf_atomic_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_dma_get_sgtable_dma_addr(struct sg_table * __kf_p0) {
    (qdf_dma_get_sgtable_dma_addr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_debug_exit(void) {
    (qdf_frag_debug_exit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_frag_debug_init(void) {
    (qdf_frag_debug_init)();
}

int __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_dma_get_sgtable(struct device * __kf_p0, void * __kf_p1, void * __kf_p2, qdf_dma_addr_t __kf_p3, size_t __kf_p4) {
    return (qdf_mem_dma_get_sgtable)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_addr(qdf_device_t __kf_p0, qdf_mem_info_t * __kf_p1) {
    return (qdf_mem_get_dma_addr)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t * __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_addr_ptr(qdf_device_t __kf_p0, qdf_mem_info_t * __kf_p1) {
    return (qdf_mem_get_dma_addr_ptr)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_get_dma_size(qdf_device_t __kf_p0, qdf_mem_info_t * __kf_p1) {
    return (qdf_mem_get_dma_size)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_paddr_from_dmaaddr(qdf_device_t __kf_p0, qdf_dma_addr_t __kf_p1) {
    return (qdf_mem_paddr_from_dmaaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_set_dma_pa(qdf_device_t __kf_p0, qdf_mem_info_t * __kf_p1, qdf_dma_addr_t __kf_p2) {
    (qdf_mem_set_dma_pa)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mem_set_dma_size(qdf_device_t __kf_p0, qdf_mem_info_t * __kf_p1, uint32_t __kf_p2) {
    (qdf_mem_set_dma_size)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_exit(void) {
    (qdf_net_buf_debug_exit)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_net_buf_debug_init(void) {
    (qdf_net_buf_debug_init)();
}

phys_addr_t __kabi_wrap_qca_cld3_wcn7750_c1_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

/* TU qdf_mem | 22 static-inline wrappers | 0 asm helpers | tracepoints=false */
