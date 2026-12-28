/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_utils_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_adaptive_11r_oui(uint8_t * __kf_p0) {
    return (is_adaptive_11r_oui)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_is_atheros_extcap_oui(uint8_t * __kf_p0) {
    return (is_atheros_extcap_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_atheros_oui(const uint8_t * __kf_p0) {
    return (is_atheros_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_bwnss_oui(uint8_t * __kf_p0) {
    return (is_bwnss_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_extender_oui(uint8_t * __kf_p0) {
    return (is_extender_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_ht_cap(uint8_t * __kf_p0) {
    return (is_ht_cap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_ht_info(uint8_t * __kf_p0) {
    return (is_ht_info)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_interop_vht(uint8_t * __kf_p0) {
    return (is_interop_vht)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_mbo_oce_oui(const uint8_t * __kf_p0) {
    return (is_mbo_oce_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_p2p_oui(const uint8_t * __kf_p0) {
    return (is_p2p_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_qca_son_oui(uint8_t * __kf_p0, uint8_t __kf_p1) {
    return (is_qca_son_oui)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_qcn_oui(uint8_t * __kf_p0) {
    return (is_qcn_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_sae_single_pmk_oui(uint8_t * __kf_p0) {
    return (is_sae_single_pmk_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_sfa_oui(uint8_t * __kf_p0) {
    return (is_sfa_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_rsnxo_oui(uint8_t * __kf_p0) {
    return (is_vendor_rsnxo_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_wifi6_rsno_oui(uint8_t * __kf_p0) {
    return (is_vendor_wifi6_rsno_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_vendor_wifi7_rsno_oui(uint8_t * __kf_p0) {
    return (is_vendor_wifi7_rsno_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_wcn_oui(uint8_t * __kf_p0) {
    return (is_wcn_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_wme_info(const uint8_t * __kf_p0) {
    return (is_wme_info)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_wme_param(const uint8_t * __kf_p0) {
    return (is_wme_param)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_wpa_oui(uint8_t * __kf_p0) {
    return (is_wpa_oui)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_wps_oui(const uint8_t * __kf_p0) {
    return (is_wps_oui)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_bootbased_boottime_ns(void) {
    return (qdf_get_bootbased_boottime_ns)();
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_adaptive_11r(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_adaptive_11r)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_esp_info(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_esp_info)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_qbssload(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_qbssload)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rates(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_rates)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_reset_11be_caps(struct scan_cache_entry * __kf_p0) {
    (util_scan_entry_reset_11be_caps)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsnxo(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_rsnxo)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_xrates(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_xrates)(__kf_p0);
}

/* TU wlan_scan_utils_api | 30 static-inline wrappers | 0 asm helpers | tracepoints=false */
