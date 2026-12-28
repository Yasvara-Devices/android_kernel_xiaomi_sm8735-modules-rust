/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::hal_srng */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_reo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/hw/wcn7750/v1/wcss_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_tracepoint.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_hw_hptp(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, uint8_t __kf_p4) {
    (hal_get_hw_hptp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_reo_reg_base_offset(hal_soc_handle_t __kf_p0) {
    return (hal_get_reo_reg_base_offset)(__kf_p0);
}

__qdf_iomem_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_window_address(struct hal_soc * __kf_p0, __qdf_iomem_t __kf_p1) {
    return (hal_get_window_address)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_reo_shared_qaddr_detach(hal_soc_handle_t __kf_p0) {
    (hal_reo_shared_qaddr_detach)(__kf_p0);
}

hal_soc_handle_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_soc_to_hal_soc_handle(struct hal_soc * __kf_p0) {
    return (hal_soc_to_hal_soc_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_hw_init(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1, bool __kf_p2, uint16_t __kf_p3) {
    (hal_srng_dst_hw_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_hw_disable(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1) {
    (hal_srng_hw_disable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_inc_flush_cnt(hal_ring_handle_t __kf_p0) {
    (hal_srng_inc_flush_cnt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_reg_his_add(struct hal_srng * __kf_p0, uint32_t __kf_p1) {
    (hal_srng_reg_his_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_reg_his_init(struct hal_srng * __kf_p0) {
    (hal_srng_reg_his_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_event(hal_ring_handle_t __kf_p0, int __kf_p1) {
    (hal_srng_set_event)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_hw_init(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1, bool __kf_p2, uint16_t __kf_p3) {
    (hal_srng_src_hw_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_write32_mb_confirm_retry(struct hal_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, bool __kf_p3) {
    (hal_write32_mb_confirm_retry)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_write_address_32_mb(struct hal_soc * __kf_p0, __qdf_iomem_t __kf_p1, uint32_t __kf_p2, bool __kf_p3) {
    (hal_write_address_32_mb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c6_qdf_alloc_high_prior_ordered_workqueue(char * __kf_p0) {
    return (qdf_alloc_high_prior_ordered_workqueue)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_inc_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_return)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_sub(int __kf_p0, qdf_atomic_t * __kf_p1) {
    (qdf_atomic_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_destroy_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_destroy_workqueue)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_disable_work(qdf_work_t * __kf_p0) {
    return (qdf_disable_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_flush_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_flush_workqueue)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_log_timestamp_to_usecs(uint64_t __kf_p0) {
    return (qdf_log_timestamp_to_usecs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_minidump_log(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_log)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_minidump_remove(void * __kf_p0, const size_t __kf_p1, const char * __kf_p2) {
    (qdf_minidump_remove)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_dma_clean_range(const void * __kf_p0, const void * __kf_p1) {
    (qdf_nbuf_dma_clean_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_dma_inv_range(const void * __kf_p0, const void * __kf_p1) {
    (qdf_nbuf_dma_inv_range)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_queue_work(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1, qdf_work_t * __kf_p2) {
    return (qdf_queue_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_trace_dp_del_reg_write(uint8_t __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint64_t __kf_p3, uint64_t __kf_p4) {
    (qdf_trace_dp_del_reg_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_t10_hal_read32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1) {
    return (hal_read32_mb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_t10_hal_write32_mb(struct hal_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (hal_write32_mb)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU hal_srng | 30 static-inline wrappers | 0 asm helpers | tracepoints=false */
