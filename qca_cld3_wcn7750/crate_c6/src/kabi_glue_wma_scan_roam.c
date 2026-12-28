/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_scan_roam */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/ol/inc/ol_htt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_nan_datapath.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_log.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_roam_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_txrx_set_vdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_vdev_param_type __kf_p2, cdp_config_param_type __kf_p3) {
    return (cdp_txrx_set_vdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cds_host_diag_log_work(qdf_wake_lock_t * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (cds_host_diag_log_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_is_macaddr_zero(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_zero)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_wlan_cm_host_roam_start(struct scheduler_msg * __kf_p0) {
    return (wlan_cm_host_roam_start)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_bss_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_bss_chan)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_mldaddr)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_is_mlo_link_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_vdev)(__kf_p0);
}

/* TU wma_scan_roam | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
