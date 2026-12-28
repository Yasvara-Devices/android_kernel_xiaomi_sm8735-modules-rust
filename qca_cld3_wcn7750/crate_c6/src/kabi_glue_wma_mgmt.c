/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_mgmt */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/pktlog/include/pktlog_ac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_legacy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_pmf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/inc/wlan_mgmt_txrx_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_bcn_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_link_force.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spatial_reuse/inc/target_if_spatial_reuse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_11be_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_dnw_api.h"

int __kabi_wrap_qca_cld3_wcn7750_c6_cdp_cfg_is_high_latency(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1) {
    return (cdp_cfg_is_high_latency)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_cdp_mgmt_send_ext(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, qdf_nbuf_t __kf_p2, uint8_t __kf_p3, uint8_t __kf_p4, uint16_t __kf_p5) {
    return (cdp_mgmt_send_ext)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_get_vdevid(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (cdp_peer_get_vdevid)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_set_wmm_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct ol_tx_wmm_param_t __kf_p2) {
    (cdp_set_wmm_param)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cds_is_driver_in_bad_state(void) {
    return (cds_is_driver_in_bad_state)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cds_is_load_or_unload_in_progress(void) {
    return (cds_is_load_or_unload_in_progress)();
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_get_nbuf(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (mgmt_txrx_get_nbuf)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_get_vdev_id(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (mgmt_txrx_get_vdev_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_rx_handler(struct wlan_objmgr_psoc * __kf_p0, qdf_nbuf_t __kf_p1, void * __kf_p2) {
    return (mgmt_txrx_rx_handler)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_mgmt_txrx_tx_completion_handler(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, void * __kf_p3) {
    return (mgmt_txrx_tx_completion_handler)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_pull_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_pull_head)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_put_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_put_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_set_protocol(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_protocol)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_trim_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    (qdf_nbuf_trim_tail)(__kf_p0, __kf_p1);
}

enum pkt_capture_mode __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_get_pktcap_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_pkt_capture_get_pktcap_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_mgmt_tx_completion(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, struct mgmt_offload_event_params * __kf_p3) {
    (ucfg_pkt_capture_mgmt_tx_completion)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wlan_is_valid_dnw(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1, enum phy_ch_width __kf_p2, enum phy_ch_width __kf_p3) {
    return (wlan_is_valid_dnw)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_pdev_id(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_pdev_id)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_get_psoc(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_psoc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_obj_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_obj_unlock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_peer_set_peer_type(struct wlan_objmgr_peer * __kf_p0, enum wlan_peer_type __kf_p1) {
    (wlan_peer_set_peer_type)(__kf_p0, __kf_p1);
}

qdf_device_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_psoc_get_qdf_dev(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_qdf_dev)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_get_link_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_link_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_op_flags_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_op_flags_clear)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_wlan_vdev_mlme_op_flags_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_op_flags_get)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_is_peer_eht_capable(tpAddStaParams __kf_p0) {
    return (wma_is_peer_eht_capable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_wma_is_peer_he_capable(tpAddStaParams __kf_p0) {
    return (wma_is_peer_he_capable)(__kf_p0);
}

/* TU wma_mgmt | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
