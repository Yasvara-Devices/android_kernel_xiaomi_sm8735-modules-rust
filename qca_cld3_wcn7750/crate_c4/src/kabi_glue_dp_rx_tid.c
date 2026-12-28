/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_tid */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_defrag.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_add_entry_alloc_list(struct dp_soc * __kf_p0, struct dp_rx_tid * __kf_p1, struct dp_peer * __kf_p2, void * __kf_p3) {
    (add_entry_alloc_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_add_entry_free_list(struct dp_soc * __kf_p0, struct dp_rx_tid * __kf_p1) {
    (add_entry_free_list)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_reo_qdesc_align(hal_soc_handle_t __kf_p0) {
    return (hal_get_reo_qdesc_align)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_reo_qdesc_size(hal_soc_handle_t __kf_p0, uint32_t __kf_p1, int __kf_p2) {
    return (hal_get_reo_qdesc_size)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_rx_max_ba_window(hal_soc_handle_t __kf_p0, int __kf_p1) {
    return (hal_get_rx_max_ba_window)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_qdesc_setup(hal_soc_handle_t __kf_p0, int __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, void * __kf_p4, qdf_dma_addr_t __kf_p5, int __kf_p6, uint8_t __kf_p7) {
    (hal_reo_qdesc_setup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_cache_clear(hal_soc_handle_t __kf_p0) {
    (hal_reo_shared_qaddr_cache_clear)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_map_nbytes_single(qdf_device_t __kf_p0, void * __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3, qdf_dma_addr_t * __kf_p4) {
    return (qdf_mem_map_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU dp_rx_tid | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
