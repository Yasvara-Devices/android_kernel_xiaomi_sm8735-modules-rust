/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_utils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_log.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spatial_reuse/inc/target_if_spatial_reuse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_wow.h"

int __kabi_wrap_qca_cld3_wcn7750_c6_cdp_fw_stats_get(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct ol_txrx_stats_req * __kf_p2, bool __kf_p3, bool __kf_p4) {
    return (cdp_fw_stats_get)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_host_get_peer_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, struct cdp_peer_stats * __kf_p3) {
    return (cdp_host_get_peer_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_ext_stats_request(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_txrx_ext_stats * __kf_p2) {
    return (cdp_txrx_ext_stats_request)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU wma_utils | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
