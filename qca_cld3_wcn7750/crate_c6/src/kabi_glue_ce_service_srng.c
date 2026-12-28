/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::ce_service_srng */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_construct_shadow_regs(void * __kf_p0) {
    return (hal_construct_shadow_regs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_get_sw_hptp(void * __kf_p0, hal_ring_handle_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3) {
    (hal_get_sw_hptp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_set_shadow_regs(void * __kf_p0) {
    return (hal_set_shadow_regs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_end(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_end_reap(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end_reap)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_access_start(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_access_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_check_and_update_hptp(struct hal_soc * __kf_p0, struct hal_srng * __kf_p1, bool __kf_p2) {
    (hal_srng_check_and_update_hptp)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_get_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_dst_get_next)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_num_valid(void * __kf_p0, hal_ring_handle_t __kf_p1, int __kf_p2) {
    return (hal_srng_dst_num_valid)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_dst_peek(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_dst_peek)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_get_hp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_hp_addr)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_get_tp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_tp_addr)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_set_msi_irq_config(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, struct hal_srng_params * __kf_p2) {
    return (hal_srng_set_msi_irq_config)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_done_val(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_done_val)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_get_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_get_next)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_get_next_reaped(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_get_next_reaped)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_num_avail(void * __kf_p0, hal_ring_handle_t __kf_p1, int __kf_p2) {
    return (hal_srng_src_num_avail)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_pending_reap_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_pending_reap_next)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c6_hal_srng_src_reap_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_reap_next)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_record_ce_srng_desc_event(struct hif_softc * __kf_p0, int __kf_p1, enum hif_ce_event_type __kf_p2, union ce_srng_desc * __kf_p3, void * __kf_p4, int __kf_p5, int __kf_p6, void * __kf_p7) {
    (hif_record_ce_srng_desc_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU ce_service_srng | 20 static-inline wrappers | 0 asm helpers | tracepoints=false */
