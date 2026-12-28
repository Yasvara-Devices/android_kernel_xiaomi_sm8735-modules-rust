/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_resource_mgr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_cdp_buffers_replenish_on_demand(struct cdp_soc_t * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (cdp_buffers_replenish_on_demand)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_num_buff_descs_info(struct cdp_soc_t * __kf_p0, uint64_t * __kf_p1, uint64_t * __kf_p2, uint32_t __kf_p3) {
    return (cdp_get_num_buff_descs_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_req_buff_descs(struct cdp_soc_t * __kf_p0, uint64_t __kf_p1, uint32_t __kf_p2) {
    return (cdp_set_req_buff_descs)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_resource_mgr_detect_tput_level_increase(struct wlan_dp_resource_mgr_ctx * __kf_p0, struct wlan_dp_resource_vote_node * __kf_p1, uint64_t __kf_p2) {
    return (wlan_dp_resource_mgr_detect_tput_level_increase)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_dp_resource_vote_node * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_resource_mgr_max_of_two_vote_nodes(struct wlan_dp_resource_vote_node * __kf_p0, struct wlan_dp_resource_vote_node * __kf_p1) {
    return (wlan_dp_resource_mgr_max_of_two_vote_nodes)(__kf_p0, __kf_p1);
}

enum wlan_phymode __kabi_wrap_qca_cld3_wcn7750_c5_wlan_peer_get_phymode(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_phymode)(__kf_p0);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_selfpeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_selfpeer)(__kf_p0);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

/* TU wlan_dp_resource_mgr | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
