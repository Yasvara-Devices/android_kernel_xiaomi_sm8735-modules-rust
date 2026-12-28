/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::target_if_direct_buf_rx_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/direct_buf_rx/src/target_if_direct_buf_rx_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/service_ready_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c6_GET_WMI_HDL_FROM_PSOC(struct wlan_objmgr_psoc * __kf_p0) {
    return (GET_WMI_HDL_FROM_PSOC)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_hal_le_srng_access_start_in_cpu_order(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_le_srng_access_start_in_cpu_order)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_lower_32_bits(qdf_dma_addr_t __kf_p0) {
    return (qdf_get_lower_32_bits)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_upper_32_bits(qdf_dma_addr_t __kf_p0) {
    return (qdf_get_upper_32_bits)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_mem_map_nbytes_single(qdf_device_t __kf_p0, void * __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3, qdf_dma_addr_t * __kf_p4) {
    return (qdf_mem_map_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_mem_unmap_nbytes_single(qdf_device_t __kf_p0, qdf_dma_addr_t __kf_p1, qdf_dma_dir_t __kf_p2, int __kf_p3) {
    (qdf_mem_unmap_nbytes_single)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_psoc_host_dbr_ring_caps * __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_dbr_ring_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_dbr_ring_caps)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_target_psoc_get_num_dbr_ring_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_num_dbr_ring_caps)(__kf_p0);
}

/* TU target_if_direct_buf_rx_main | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
