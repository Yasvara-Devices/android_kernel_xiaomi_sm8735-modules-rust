/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::target_if_coap */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/coap/core/inc/wlan_coap_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/coap/inc/target_if_coap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/wmi/inc/wmi_unified_coap_api.h"

struct wlan_coap_comp_priv * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_get_vdev_coap_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_get_vdev_coap_obj)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_add_keepalive_pattern_cmd(wmi_unified_t __kf_p0, struct coap_offload_periodic_tx_param * __kf_p1) {
    return (wmi_unified_coap_add_keepalive_pattern_cmd)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_add_pattern_cmd(wmi_unified_t __kf_p0, struct coap_offload_reply_param * __kf_p1) {
    return (wmi_unified_coap_add_pattern_cmd)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_cache_get(wmi_unified_t __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (wmi_unified_coap_cache_get)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_del_keepalive_pattern_cmd(wmi_unified_t __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (wmi_unified_coap_del_keepalive_pattern_cmd)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_del_pattern_cmd(wmi_unified_t __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    return (wmi_unified_coap_del_pattern_cmd)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wmi_unified_coap_extract_buf_info(wmi_unified_t __kf_p0, void * __kf_p1, struct coap_buf_info * __kf_p2) {
    return (wmi_unified_coap_extract_buf_info)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU target_if_coap | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
