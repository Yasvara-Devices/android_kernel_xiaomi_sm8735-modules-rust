/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::wmi_unified_tlv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wmi_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_version_allowlist.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_apf_tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_action_oui_tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_wds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_11be_tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_utils_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4_cdp_get_opt_dp_ctrl_refill_cap(ol_txrx_soc_handle __kf_p0) {
    return (cdp_get_opt_dp_ctrl_refill_cap)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_extract_mgmt_rx_mlo_link_removal_tlv_count(int __kf_p0, struct mgmt_rx_event_params * __kf_p1) {
    (extract_mgmt_rx_mlo_link_removal_tlv_count)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_upper_32_bits(qdf_dma_addr_t __kf_p0) {
    return (qdf_get_upper_32_bits)(__kf_p0);
}

qdf_dma_addr_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_get_frag_paddr(qdf_nbuf_t __kf_p0, unsigned int __kf_p1) {
    return (qdf_nbuf_get_frag_paddr)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_map_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    return (qdf_nbuf_map_single)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_unmap_single(qdf_device_t __kf_p0, qdf_nbuf_t __kf_p1, qdf_dma_dir_t __kf_p2) {
    (qdf_nbuf_unmap_single)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_wmi_align(uint32_t __kf_p0) {
    return (wmi_align)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_ap_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_ap_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_atf_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_atf_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_enable_bcn_ratecode(uint32_t * __kf_p0) {
    (wmi_enable_bcn_ratecode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_extscan_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_extscan_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_ocb_attach_tlv(wmi_unified_t __kf_p0) {
    (wmi_ocb_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_smart_ant_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_smart_ant_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_wds_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_wds_attach_tlv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wmi_wifi_radar_attach_tlv(struct wmi_unified * __kf_p0) {
    (wmi_wifi_radar_attach_tlv)(__kf_p0);
}

/* TU wmi_unified_tlv | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
