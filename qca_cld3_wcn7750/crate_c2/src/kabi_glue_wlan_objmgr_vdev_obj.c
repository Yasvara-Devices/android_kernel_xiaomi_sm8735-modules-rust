/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_objmgr_vdev_obj */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_global_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_pdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_mlo_dev_ctxt_attach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_mlo_dev_ctxt_attach)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_acquire_vdev_mlo_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_acquire_vdev_mlo_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_create_vdev_mlo_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_create_vdev_mlo_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_destroy_vdev_mlo_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_destroy_vdev_mlo_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_init_ml_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_objmgr_vdev_init_ml_peer_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_deinit_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_objmgr_vdev_trace_deinit_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_del_ref_list(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_objmgr_vdev_trace_del_ref_list)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_vdev_trace_init_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_objmgr_vdev_trace_init_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_dec_mlo_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_dec_mlo_vdev_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_decr_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_decr_peer_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_decr_temp_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_decr_temp_peer_count)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_max_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_max_peer_count)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_peer_count)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_temp_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_temp_peer_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_inc_mlo_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_inc_mlo_vdev_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_incr_peer_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_incr_temp_peer_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_incr_temp_peer_count)(__kf_p0);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_next_peer_of_vdev(qdf_list_t * __kf_p0, struct wlan_objmgr_peer * __kf_p1) {
    return (wlan_peer_get_next_peer_of_vdev)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_mlme_get_mldaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_mldaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_release_vdev_mlo_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_release_vdev_mlo_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_init_skip_pumac_cnt(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_init_skip_pumac_cnt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_feat_ext2_cap_clear)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_feat_ext2_cap_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_feat_ext2_cap_set(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_feat_ext2_cap_set)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_mldaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_mldaddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_linkaddr(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_vdev_mlme_set_linkaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_macaddr(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_vdev_mlme_set_macaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mataddr(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_vdev_mlme_set_mataddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mldaddr(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_vdev_mlme_set_mldaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_mlo_sap_sync_disable(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_mlo_sap_sync_disable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_opmode(struct wlan_objmgr_vdev * __kf_p0, enum QDF_OPMODE __kf_p1) {
    (wlan_vdev_mlme_set_opmode)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_peer_list_peek_head(qdf_list_t * __kf_p0) {
    return (wlan_vdev_peer_list_peek_head)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_bsspeer(struct wlan_objmgr_vdev * __kf_p0, struct wlan_objmgr_peer * __kf_p1) {
    (wlan_vdev_set_bsspeer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_pdev(struct wlan_objmgr_vdev * __kf_p0, struct wlan_objmgr_pdev * __kf_p1) {
    (wlan_vdev_set_pdev)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_set_selfpeer(struct wlan_objmgr_vdev * __kf_p0, struct wlan_objmgr_peer * __kf_p1) {
    (wlan_vdev_set_selfpeer)(__kf_p0, __kf_p1);
}

/* TU wlan_objmgr_vdev_obj | 35 static-inline wrappers | 0 asm helpers | tracepoints=false */
