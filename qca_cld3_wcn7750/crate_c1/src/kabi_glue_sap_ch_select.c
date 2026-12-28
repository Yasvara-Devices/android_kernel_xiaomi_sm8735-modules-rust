/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::sap_ch_select */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/csr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_ch_select.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_is_noise_floor_invalid(uint32_t __kf_p0) {
    return (is_noise_floor_invalid)(__kf_p0);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_get_real_ns(void) {
    return (qdf_ktime_get_real_ns)();
}

struct channel_info * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_channel(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_channel)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_channel_frequency(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_channel_frequency)(__kf_p0);
}

enum wlan_phymode __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_phymode(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_phymode)(__kf_p0);
}

/* TU sap_ch_select | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
