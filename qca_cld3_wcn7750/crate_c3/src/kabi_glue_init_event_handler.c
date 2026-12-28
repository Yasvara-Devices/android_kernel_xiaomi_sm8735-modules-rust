/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::init_event_handler */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/inc/target_if_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_event_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/service_ready_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_cmd_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_setup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/inc/target_if_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_obj_mgmt_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cdp_peer_map_attach(ol_txrx_soc_handle __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint8_t __kf_p3) {
    return (cdp_peer_map_attach)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cdp_soc_set_param(ol_txrx_soc_handle __kf_p0, enum cdp_soc_param_t __kf_p1, uint32_t __kf_p2) {
    return (cdp_soc_set_param)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_add_11ax_modes(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    (target_if_add_11ax_modes)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_atf_cfg_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_atf_cfg_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_btcoex_cfg_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_btcoex_cfg_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_cfr_support_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_cfr_support_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_eapol_minrate_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_eapol_minrate_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_lteu_cfg_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_lteu_cfg_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_mesh_support_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_mesh_support_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_peer_cfg_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_peer_cfg_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_print_service_ready_ext_param(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    (target_if_print_service_ready_ext_param)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_target_if_reg_set_afc_dev_type(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    return (target_if_reg_set_afc_dev_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_pktlog_checksum(struct wlan_objmgr_pdev * __kf_p0, struct target_psoc_info * __kf_p1, uint32_t __kf_p2) {
    (target_if_set_pktlog_checksum)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_regulatory_eirp_preferred_support(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_set_regulatory_eirp_preferred_support)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_twt_ap_pdev_count(struct tgt_info * __kf_p0, struct target_psoc_info * __kf_p1) {
    (target_if_set_twt_ap_pdev_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_smart_antenna_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_smart_antenna_enable)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_target_if_sw_version_check(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    return (target_if_sw_version_check)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_wifi_radar_support_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_wifi_radar_support_enable)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_radios_for_mode(struct target_psoc_info * __kf_p0, uint8_t __kf_p1) {
    return (target_psoc_get_num_radios_for_mode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_num_radios(struct target_psoc_info * __kf_p0, uint8_t __kf_p1) {
    (target_psoc_set_num_radios)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_tgt_if_set_reg_afc_configure(struct target_psoc_info * __kf_p0, struct wlan_objmgr_psoc * __kf_p1) {
    (tgt_if_set_reg_afc_configure)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_ipa_set_fw_cap_opt_dp_ctrl(void * __kf_p0, bool __kf_p1) {
    return (wlan_ipa_set_fw_cap_opt_dp_ctrl)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_hw_macaddr(struct wlan_objmgr_pdev * __kf_p0, uint8_t * __kf_p1) {
    (wlan_pdev_set_hw_macaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_max_peer_count(struct wlan_objmgr_pdev * __kf_p0, uint16_t __kf_p1) {
    (wlan_pdev_set_max_peer_count)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_max_peer_count(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_max_peer_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_feat_cap_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_feat_cap_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext2_cap_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_fw_ext2_cap_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_clear(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_fw_ext_cap_clear)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_op_flag_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_op_flag_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_hw_macaddr(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    (wlan_psoc_set_hw_macaddr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_max_peer_count(struct wlan_objmgr_psoc * __kf_p0, uint16_t __kf_p1) {
    (wlan_psoc_set_max_peer_count)(__kf_p0, __kf_p1);
}

/* TU init_event_handler | 31 static-inline wrappers | 0 asm helpers | tracepoints=false */
