/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_cp_stats_mc_tgt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_defs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/inc/target_if_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_obj_mgr_handler.h"

struct wlan_lmac_if_cp_stats_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_target_if_cp_stats_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_cp_stats_get_tx_ops)(__kf_p0);
}

struct pdev_cp_stats * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_pdev_stats_obj(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_cp_stats_get_pdev_stats_obj)(__kf_p0);
}

struct peer_cp_stats * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_peer_stats_obj(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_cp_stats_get_peer_stats_obj)(__kf_p0);
}

struct psoc_cp_stats * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_psoc_stats_obj(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_cp_stats_get_psoc_stats_obj)(__kf_p0);
}

struct vdev_cp_stats * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_get_vdev_stats_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cp_stats_get_vdev_stats_obj)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_pdev_obj_lock(struct pdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_pdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_pdev_obj_unlock(struct pdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_pdev_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_peer_obj_lock(struct peer_cp_stats * __kf_p0) {
    (wlan_cp_stats_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_peer_obj_unlock(struct peer_cp_stats * __kf_p0) {
    (wlan_cp_stats_peer_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_vdev_obj_lock(struct vdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_cp_stats_vdev_obj_unlock(struct vdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_vdev_obj_unlock)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_pdev_get_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_peer_count)(__kf_p0);
}

enum wlan_peer_type __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_peer_type(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_peer_type)(__kf_p0);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

/* TU wlan_cp_stats_mc_tgt_api | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
