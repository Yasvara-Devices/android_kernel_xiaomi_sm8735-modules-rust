/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_data_stall_detection */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_data_stall_detection.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_log.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_data_stall_cb_deregister(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(struct data_stall_event_info *)) {
    return (cdp_data_stall_cb_deregister)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_data_stall_cb_register(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void (*__kf_p2)(struct data_stall_event_info *)) {
    return (cdp_data_stall_cb_register)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_display_stats(ol_txrx_soc_handle __kf_p0, uint16_t __kf_p1, enum qdf_stats_verbosity_level __kf_p2) {
    return (cdp_display_stats)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_hdd_data_stall_detection | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
