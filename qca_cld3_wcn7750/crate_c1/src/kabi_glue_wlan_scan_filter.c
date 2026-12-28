/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_filter */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_cache_db_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_is_bss_type_match(enum wlan_bss_type __kf_p0, union wlan_capability __kf_p1) {
    return (util_is_bss_type_match)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_is_bssid_match(struct qdf_mac_addr * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (util_is_bssid_match)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_mdie_match(uint16_t __kf_p0, struct rsn_mdie * __kf_p1) {
    return (util_mdie_match)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ehtcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ehtcap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ehtop(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ehtop)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_hecap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_hecap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_htcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_htcap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_is_hidden_ap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_is_hidden_ap)(__kf_p0);
}

struct qdf_mac_addr * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_mldaddr(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_mldaddr)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_self_linkid(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_self_linkid)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_vhtcap(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_vhtcap)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wapi(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wapi)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wpa(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wpa)(__kf_p0);
}

/* TU wlan_scan_filter | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
