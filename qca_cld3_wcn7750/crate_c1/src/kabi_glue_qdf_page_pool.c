/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_page_pool */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_page_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"

int __kabi_wrap_qca_cld3_wcn7750_c1_get_order(unsigned long __kf_p0) {
    return (get_order)(__kf_p0);
}

struct page * __kabi_wrap_qca_cld3_wcn7750_c1_page_pool_dev_alloc_frag(struct page_pool * __kf_p0, unsigned int * __kf_p1, unsigned int __kf_p2) {
    return (page_pool_dev_alloc_frag)(__kf_p0, __kf_p1, __kf_p2);
}

struct page * __kabi_wrap_qca_cld3_wcn7750_c1_page_pool_dev_alloc_pages(struct page_pool * __kf_p0) {
    return (page_pool_dev_alloc_pages)(__kf_p0);
}

dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c1_page_pool_get_dma_addr(const struct page * __kf_p0) {
    return (page_pool_get_dma_addr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_page_pool_put_full_page(struct page_pool * __kf_p0, struct page * __kf_p1, bool __kf_p2) {
    (page_pool_put_full_page)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_ptr_ring_empty(struct ptr_ring * __kf_p0) {
    return (ptr_ring_empty)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_ptr_ring_full_bh(struct ptr_ring * __kf_p0) {
    return (ptr_ring_full_bh)(__kf_p0);
}

/* TU qdf_page_pool | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
