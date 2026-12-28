/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_bss_scoring */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_psoc_mlme.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/wfa_config/dispatcher/inc/wlan_wfa_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"

uint64_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_mem_zero(void * __kf_p0, uint32_t __kf_p1) {
    (qdf_mem_zero)(__kf_p0, __kf_p1);
}

struct scan_cache_entry * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_copy_cache_entry(struct scan_cache_entry * __kf_p0) {
    return (util_scan_copy_cache_entry)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ehtcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ehtcap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_esp_info(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_esp_info)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_hecap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_hecap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_htcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_htcap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ie_data(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ie_data)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_ie_len(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ie_len)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_mbo_oce(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_mbo_oce)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_qbssload(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_qbssload)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_rsnxo(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_rsnxo)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_self_linkid(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_self_linkid)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_vhtcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_vhtcap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_wifi6_rsno(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wifi6_rsno)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_util_scan_entry_wifi7_rsno(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wifi7_rsno)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_ap_tx_pwr_ie(uint8_t * __kf_p0, int8_t * __kf_p1) {
    return (wlan_parse_oce_ap_tx_pwr_ie)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_assoc_disallowed_ie(uint8_t * __kf_p0, uint8_t * __kf_p1) {
    return (wlan_parse_oce_assoc_disallowed_ie)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_reduced_wan_metrics_ie(uint8_t * __kf_p0, struct oce_reduced_wan_metrics * __kf_p1) {
    return (wlan_parse_oce_reduced_wan_metrics_ie)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_parse_oce_subnet_id_ie(uint8_t * __kf_p0) {
    return (wlan_parse_oce_subnet_id_ie)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_scan_entries_contain_cmn_akm(struct scan_cache_entry * __kf_p0, struct scan_cache_entry * __kf_p1) {
    return (wlan_scan_entries_contain_cmn_akm)(__kf_p0, __kf_p1);
}

/* TU wlan_cm_bss_scoring | 23 static-inline wrappers | 0 asm helpers | tracepoints=false */
