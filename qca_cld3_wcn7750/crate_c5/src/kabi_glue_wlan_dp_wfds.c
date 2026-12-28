/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_wfds */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_wfds.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_get_rx_bm_id(struct dp_soc * __kf_p0) {
    return (dp_rx_get_rx_bm_id)(__kf_p0);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_get_hp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_hp_addr)(__kf_p0, __kf_p1);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_get_tp_addr(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_get_tp_addr)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_hal_handle(struct hif_opaque_softc * __kf_p0) {
    return (hif_get_hal_handle)(__kf_p0);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_alloc_unbound_workqueue(char * __kf_p0) {
    return (qdf_alloc_unbound_workqueue)(__kf_p0);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_mem_paddr_from_dmaaddr(qdf_device_t __kf_p0, qdf_dma_addr_t __kf_p1) {
    return (qdf_mem_paddr_from_dmaaddr)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_wfds | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
