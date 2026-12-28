/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_buffer_pool */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_buffer_pool.h"

int __kabi_wrap_qca_cld3_wcn7750_c4_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_page_pool_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, qdf_page_pool_t __kf_p4, uint32_t * __kf_p5, const char * __kf_p6, uint32_t __kf_p7) {
    return (qdf_nbuf_page_pool_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_dequeue(qdf_nbuf_queue_head_t * __kf_p0) {
    return (qdf_nbuf_queue_head_dequeue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_enqueue_tail(qdf_nbuf_queue_head_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_queue_head_enqueue_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_init(qdf_nbuf_queue_head_t * __kf_p0) {
    (qdf_nbuf_queue_head_init)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_queue_head_qlen(qdf_nbuf_queue_head_t * __kf_p0) {
    return (qdf_nbuf_queue_head_qlen)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_track_map_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    return (qdf_nbuf_track_map_single)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_page_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_alloc_frag(qdf_page_pool_t __kf_p0, uint32_t * __kf_p1, size_t __kf_p2) {
    return (qdf_page_pool_alloc_frag)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_page_pool_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_create(qdf_device_t __kf_p0, size_t __kf_p1, size_t __kf_p2, qdf_dma_dir_t __kf_p3) {
    return (qdf_page_pool_create)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_destroy(qdf_page_pool_t __kf_p0) {
    (qdf_page_pool_destroy)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_empty(qdf_page_pool_t __kf_p0) {
    return (qdf_page_pool_empty)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_full_bh(qdf_page_pool_t __kf_p0) {
    return (qdf_page_pool_full_bh)(__kf_p0);
}

dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_get_dma_addr(qdf_page_t __kf_p0) {
    return (qdf_page_pool_get_dma_addr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_page_pool_put_page(qdf_page_pool_t __kf_p0, qdf_page_t __kf_p1, bool __kf_p2) {
    (qdf_page_pool_put_page)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

qdf_page_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_virt_to_head_page(void * __kf_p0) {
    return (qdf_virt_to_head_page)(__kf_p0);
}

/* TU dp_rx_buffer_pool | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
