/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_rx_monitor */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rx_monitor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_mon.h"

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_mon_vdev_from_pdev(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_mon_vdev_from_pdev)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_reset_monitor_mode(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, u_int8_t __kf_p2) {
    return (cdp_reset_monitor_mode)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_cdp_set_monitor_mode(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    return (cdp_set_monitor_mode)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wlan_hdd_rx_monitor | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
