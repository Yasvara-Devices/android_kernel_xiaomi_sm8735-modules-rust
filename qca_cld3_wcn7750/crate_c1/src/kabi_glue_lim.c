/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::lim */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wni_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/ani_global.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/lim_admit_control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/sch_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_assoc_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_prop_exts_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_ser_des_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_security_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/wmm_apsd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/rrm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/lim_ft.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/system/inc/sys_startup.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/nan/nan_datapath.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/nan/inc/os_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_cfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_twt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_mgr_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_send_messages.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/include/lim_process_fils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/inc/host_diag_core_log.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/denylist_mgr/dispatcher/inc/wlan_dlm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/son/dispatcher/inc/son_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_epcs_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/inc/wlan_dcs_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/utils/inc/utils_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_dnw_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/dispatcher/inc/wlan_twt_cfg_ext_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_ieee80211_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/dispatcher/inc/wlan_cp_stats_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_pasn_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_obj_mgr_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_sme_req_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/utils/inc/dot11fdefs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_pasn_peer_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_ucfg_ext_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"

mac_handle_t __kabi_wrap_qca_cld3_wcn7750_c1_MAC_HANDLE(struct mac_context * __kf_p0) {
    return (MAC_HANDLE)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_test_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_bit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_aead_encrypt_assoc_rsp(struct mac_context * __kf_p0, struct pe_session * __kf_p1, uint8_t * __kf_p2, uint32_t * __kf_p3, unsigned char *__kf_p4) {
    return (aead_encrypt_assoc_rsp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_requestprocess(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint16_t __kf_p4, uint16_t __kf_p5, uint16_t __kf_p6, uint16_t __kf_p7) {
    return (cdp_addba_requestprocess)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_resp_tx_completion(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, int __kf_p4) {
    return (cdp_addba_resp_tx_completion)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_addba_responsesetup(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint8_t * __kf_p4, uint16_t * __kf_p5, uint16_t * __kf_p6, uint16_t * __kf_p7) {
    return (cdp_addba_responsesetup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_cdp_cfg_get_peer_unmap_conf_support(ol_txrx_soc_handle __kf_p0) {
    return (cdp_cfg_get_peer_unmap_conf_support)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_delba_process(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, int __kf_p3, uint16_t __kf_p4) {
    return (cdp_delba_process)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_delba_tx_completion(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, int __kf_p4) {
    return (cdp_delba_tx_completion)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_delete(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    (cdp_peer_delete)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_delete_sync(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, QDF_STATUS (*__kf_p3)(unsigned char, unsigned int, unsigned short *), uint32_t __kf_p4) {
    (cdp_peer_delete_sync)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_cdp_peer_teardown(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (cdp_peer_teardown)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cdp_tid_update_ba_win_size(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint16_t __kf_p4) {
    return (cdp_tid_update_ba_win_size)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_ch_width_in_mhz(enum phy_ch_width __kf_p0) {
    return (ch_width_in_mhz)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cm_process_preauth_req(struct scheduler_msg * __kf_p0) {
    return (cm_process_preauth_req)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_cm_process_reassoc_req(struct scheduler_msg * __kf_p0) {
    return (cm_process_reassoc_req)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_add_fils_data_to_auth_rsp_frame(struct pe_session * __kf_p0, uint8_t * __kf_p1, unsigned char *__kf_p2) {
    (lim_add_fils_data_to_auth_rsp_frame)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_lim_add_ft_sta_self(struct mac_context * __kf_p0, uint16_t __kf_p1, struct pe_session * __kf_p2) {
    return (lim_add_ft_sta_self)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_lim_admit_control_add_sta(struct mac_context * __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2) {
    return (lim_admit_control_add_sta)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_connect_skip_join_for_gc(struct pe_session * __kf_p0) {
    return (lim_connect_skip_join_for_gc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_copy_u16(uint8_t * __kf_p0, uint16_t __kf_p1) {
    (lim_copy_u16)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_crc_update(uint32_t __kf_p0, uint8_t __kf_p1) {
    return (lim_crc_update)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_create_timers_host_roam(struct mac_context * __kf_p0) {
    return (lim_create_timers_host_roam)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_deactivate_and_change_timer_host_roam(struct mac_context * __kf_p0, uint32_t __kf_p1) {
    (lim_deactivate_and_change_timer_host_roam)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_deactivate_timers_host_roam(struct mac_context * __kf_p0) {
    (lim_deactivate_timers_host_roam)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_delete_timers_host_roam(struct mac_context * __kf_p0) {
    (lim_delete_timers_host_roam)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_ft_cleanup_pre_auth_info(struct mac_context * __kf_p0, struct pe_session * __kf_p1) {
    (lim_ft_cleanup_pre_auth_info)(__kf_p0, __kf_p1);
}

struct pe_fils_session * __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_fils_info(struct pe_session * __kf_p0, unsigned char *__kf_p1) {
    return (lim_get_fils_info)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_ielen_from_bss_description(struct bss_description * __kf_p0) {
    return (lim_get_ielen_from_bss_description)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_phy_mode(struct mac_context * __kf_p0, uint32_t * __kf_p1, struct pe_session * __kf_p2) {
    (lim_get_phy_mode)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_punc_chan_bit_map(struct pe_session * __kf_p0) {
    return (lim_get_punc_chan_bit_map)(__kf_p0);
}

enum reg_wifi_band __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_rf_band(uint32_t __kf_p0) {
    return (lim_get_rf_band)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_rf_band_new(struct mac_context * __kf_p0, enum reg_wifi_band * __kf_p1, struct pe_session * __kf_p2) {
    (lim_get_rf_band_new)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_session_he_frag_cap(struct pe_session * __kf_p0) {
    return (lim_get_session_he_frag_cap)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u16(uint8_t * __kf_p0) {
    return (lim_get_u16)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_get_u32(uint8_t * __kf_p0) {
    return (lim_get_u32)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_add_bss_in_re_assoc_context(struct mac_context * __kf_p0, tpDphHashNode __kf_p1, struct pe_session * __kf_p2) {
    (lim_handle_add_bss_in_re_assoc_context)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_del_bss_in_re_assoc_context(struct mac_context * __kf_p0, tpDphHashNode __kf_p1, struct pe_session * __kf_p2) {
    (lim_handle_del_bss_in_re_assoc_context)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_handle_ft_pre_auth_rsp(struct mac_context * __kf_p0, QDF_STATUS __kf_p1, uint8_t * __kf_p2, uint16_t __kf_p3, struct pe_session * __kf_p4) {
    (lim_handle_ft_pre_auth_rsp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_increase_fils_sequence_number(struct pe_session * __kf_p0) {
    (lim_increase_fils_sequence_number)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_lim_install_fils_key(struct pe_session * __kf_p0, const void * __kf_p1) {
    return (lim_install_fils_key)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_add_sta_params_eht_capable(tpAddStaParams __kf_p0) {
    return (lim_is_add_sta_params_eht_capable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_fils_connection(struct pe_session * __kf_p0) {
    return (lim_is_fils_connection)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_he_6ghz_band(struct pe_session * __kf_p0) {
    return (lim_is_he_6ghz_band)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_reassoc_in_progress(struct mac_context * __kf_p0, struct pe_session * __kf_p1) {
    return (lim_is_reassoc_in_progress)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_roam_synch_in_progress(struct wlan_objmgr_psoc * __kf_p0, struct pe_session * __kf_p1) {
    return (lim_is_roam_synch_in_progress)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_session_eht_capable(struct pe_session * __kf_p0) {
    return (lim_is_session_eht_capable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_session_he_capable(struct pe_session * __kf_p0) {
    return (lim_is_session_he_capable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_sta_eht_capable(tpDphHashNode __kf_p0) {
    return (lim_is_sta_eht_capable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_is_sta_he_capable(tpDphHashNode __kf_p0) {
    return (lim_is_sta_he_capable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_deinit_session(struct mac_context * __kf_p0, struct sir_delete_session * __kf_p1) {
    (lim_passthrough_deinit_session)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_init_session(struct mac_context * __kf_p0, struct sir_create_session * __kf_p1) {
    (lim_passthrough_init_session)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_passthrough_peer_setup(struct mac_context * __kf_p0, struct sir_passthru_peer_setup_msg * __kf_p1) {
    (lim_passthrough_peer_setup)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_passthru_add_sta_rsp(struct mac_context * __kf_p0, struct pe_session * __kf_p1, tAddStaParams * __kf_p2) {
    (lim_passthru_add_sta_rsp)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_passthru_peer_del(struct mac_context * __kf_p0, struct sir_passthru_peer_del_msg * __kf_p1) {
    (lim_passthru_peer_del)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_post_mlm_message(struct mac_context * __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    (lim_post_mlm_message)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_post_msg_to_process_deferred_queue(struct mac_context * __kf_p0) {
    (lim_post_msg_to_process_deferred_queue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_post_reassoc_failure(struct mac_context * __kf_p0, tSirResultCodes __kf_p1, uint16_t __kf_p2, struct pe_session * __kf_p3) {
    (lim_post_reassoc_failure)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_post_sme_message(struct mac_context * __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    (lim_post_sme_message)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_ft_preauth_rsp_timeout(struct mac_context * __kf_p0) {
    (lim_process_ft_preauth_rsp_timeout)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_ft_reassoc_req(struct mac_context * __kf_p0, tLimMlmReassocReq * __kf_p1) {
    (lim_process_mlm_ft_reassoc_req)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_reassoc_cnf(struct mac_context * __kf_p0, uint32_t * __kf_p1) {
    (lim_process_mlm_reassoc_cnf)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_mlm_reassoc_req(struct mac_context * __kf_p0, tLimMlmReassocReq * __kf_p1) {
    (lim_process_mlm_reassoc_req)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_rx_scan_handler(struct wlan_objmgr_vdev * __kf_p0, struct scan_event * __kf_p1, void * __kf_p2) {
    (lim_process_rx_scan_handler)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_process_sta_mlm_add_bss_rsp_ft(struct mac_context * __kf_p0, struct add_bss_rsp * __kf_p1, struct pe_session * __kf_p2) {
    (lim_process_sta_mlm_add_bss_rsp_ft)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_restore_pre_reassoc_state(struct mac_context * __kf_p0, tSirResultCodes __kf_p1, uint16_t __kf_p2, struct pe_session * __kf_p3) {
    (lim_restore_pre_reassoc_state)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_send_reassoc_req_mgmt_frame(struct mac_context * __kf_p0, tLimMlmReassocReq * __kf_p1, struct pe_session * __kf_p2) {
    (lim_send_reassoc_req_mgmt_frame)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_send_retry_reassoc_req_frame(struct mac_context * __kf_p0, tLimMlmReassocReq * __kf_p1, struct pe_session * __kf_p2) {
    (lim_send_retry_reassoc_req_frame)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_set_chan_switch_puncture(struct pe_session * __kf_p0, uint16_t __kf_p1) {
    (lim_set_chan_switch_puncture)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_lim_sta_reassoc_error_handler(struct reassoc_params * __kf_p0) {
    return (lim_sta_reassoc_error_handler)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_lim_sys_process_mmh_msg_api(struct mac_context * __kf_p0, struct scheduler_msg * __kf_p1) {
    (lim_sys_process_mmh_msg_api)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_lim_truncate_ppet(uint8_t * __kf_p0, uint32_t __kf_p1) {
    return (lim_truncate_ppet)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_lim_verify_fils_params_assoc_req(struct mac_context * __kf_p0, struct pe_session * __kf_p1, tpSirAssocReq __kf_p2, unsigned char *__kf_p3) {
    return (lim_verify_fils_params_assoc_req)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ml_peerlist_lock_acquire(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ml_peerlist_lock_release(struct wlan_mlo_peer_list * __kf_p0) {
    (ml_peerlist_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_mlo_update_connected_links(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (mlo_update_connected_links)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_pe_allocate_dph_node_array_buffer(void) {
    return (pe_allocate_dph_node_array_buffer)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_pe_free_dph_node_array_buffer(void) {
    (pe_free_dph_node_array_buffer)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_populate_dot11f_fils_params_assoc_rsp(struct mac_context * __kf_p0, tDot11fAssocResponse * __kf_p1, struct pe_session * __kf_p2, unsigned char *__kf_p3) {
    (populate_dot11f_fils_params_assoc_rsp)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_log_timestamp(void) {
    return (qdf_get_log_timestamp)();
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_monotonic_boottime(void) {
    return (qdf_get_monotonic_boottime)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_random_bytes(void * __kf_p0, int __kf_p1) {
    (qdf_get_random_bytes)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c1_qdf_get_system_timestamp(void) {
    return (qdf_get_system_timestamp)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_broadcast(const struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_broadcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_equal(const struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    return (qdf_is_macaddr_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_is_macaddr_group(struct qdf_mac_addr * __kf_p0) {
    return (qdf_is_macaddr_group)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_list_size(qdf_list_t * __kf_p0) {
    return (qdf_list_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_mtrace(QDF_MODULE_ID __kf_p0, QDF_MODULE_ID __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4) {
    (qdf_mtrace)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_clone(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_clone)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_data_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_data_len)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_put_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_put_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_set_protocol(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_protocol)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_set_macaddr_broadcast(struct qdf_mac_addr * __kf_p0) {
    (qdf_set_macaddr_broadcast)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_system_time_before(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_before)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_zero_macaddr(struct qdf_mac_addr * __kf_p0) {
    (qdf_zero_macaddr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_reg_is_chan_enum_invalid(enum channel_enum __kf_p0) {
    return (reg_is_chan_enum_invalid)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_sir_compare_mac_addr(unsigned char *__kf_p0, unsigned char *__kf_p1) {
    return (sir_compare_mac_addr)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_sir_copy_mac_addr(unsigned char *__kf_p0, unsigned char *__kf_p1) {
    (sir_copy_mac_addr)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_sir_read_u16(uint8_t * __kf_p0) {
    return (sir_read_u16)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_sir_read_u32(uint8_t * __kf_p0) {
    return (sir_read_u32)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_sir_swap_u16if_needed(uint16_t __kf_p0) {
    return (sir_swap_u16if_needed)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_sir_swap_u32if_needed(uint32_t __kf_p0) {
    return (sir_swap_u32if_needed)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_vht_for_24ghz(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_vht_for_24ghz)(__kf_p0, __kf_p1);
}

enum pkt_capture_mode __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_get_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_pkt_capture_get_mode)(__kf_p0);
}

enum pkt_capture_mode __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_get_pktcap_mode(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_pkt_capture_get_pktcap_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_pkt_capture_record_channel(struct wlan_objmgr_vdev * __kf_p0) {
    (ucfg_pkt_capture_record_channel)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_frame_len(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_frame_len)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_frame_ptr(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_frame_ptr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ie_data(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ie_data)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ie_len(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ie_len)(__kf_p0);
}

struct wlan_ssid * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ssid(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ssid)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wifi6_rsno(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wifi6_rsno)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_wifi7_rsno(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_wifi7_rsno)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_free_cache_entry(struct scan_cache_entry * __kf_p0) {
    (util_scan_free_cache_entry)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_is_null_ssid(struct wlan_ssid * __kf_p0) {
    return (util_scan_is_null_ssid)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cm_is_auth_type_11r(struct wlan_mlme_psoc_ext_obj * __kf_p0, struct wlan_objmgr_vdev * __kf_p1, bool __kf_p2) {
    return (wlan_cm_is_auth_type_11r)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_cm_is_vdev_roam_reassoc_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cm_is_vdev_roam_reassoc_state)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_crypto_is_data_protected(const void * __kf_p0) {
    return (wlan_crypto_is_data_protected)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_add_bssid_to_reject_list(struct wlan_objmgr_pdev * __kf_p0, struct reject_ap_info * __kf_p1) {
    return (wlan_dlm_add_bssid_to_reject_list)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dlm_get_rssi_denylist_threshold(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_dlm_get_rssi_denylist_threshold)(__kf_p0);
}

enum phy_ch_width __kabi_wrap_qca_cld3_wcn7750_c1_wlan_dnw_update_bandwidth(struct wlan_objmgr_vdev * __kf_p0, enum phy_ch_width __kf_p1) {
    return (wlan_dnw_update_bandwidth)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_get_adaptive_11r_enabled(struct wlan_mlme_lfr_cfg * __kf_p0) {
    return (wlan_get_adaptive_11r_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_is_dnw_in_progress(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    return (wlan_is_dnw_in_progress)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_is_valid_dnw(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1, enum phy_ch_width __kf_p2, enum phy_ch_width __kf_p3) {
    return (wlan_is_valid_dnw)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_get_vdev(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_vdev)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_peer_mlme_get_mldaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_mlme_get_mldaddr)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_entries_contain_cmn_akm(struct scan_cache_entry * __kf_p0, struct scan_cache_entry * __kf_p1) {
    return (wlan_scan_entries_contain_cmn_akm)(__kf_p0, __kf_p1);
}

qdf_list_t * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_get_result(struct wlan_objmgr_pdev * __kf_p0, struct scan_filter * __kf_p1) {
    return (wlan_scan_get_result)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_purge_results(qdf_list_t * __kf_p0) {
    return (wlan_scan_purge_results)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_anqp_frame(struct wlan_objmgr_vdev * __kf_p0, int __kf_p1, uint8_t * __kf_p2, uint16_t __kf_p3, void * __kf_p4, uint8_t * __kf_p5) {
    return (wlan_son_anqp_frame)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_opmode(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t * __kf_p3) {
    return (wlan_son_deliver_opmode)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_rrm_rpt(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2, uint32_t __kf_p3) {
    return (wlan_son_deliver_rrm_rpt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_deliver_smps(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (wlan_son_deliver_smps)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_ind_assoc_req_frm(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, bool __kf_p2, uint8_t * __kf_p3, uint16_t __kf_p4, QDF_STATUS __kf_p5) {
    (wlan_son_ind_assoc_req_frm)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_son_peer_is_kickout_allow(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1) {
    return (wlan_son_peer_is_kickout_allow)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_update_mlo_reject_ap_info(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1, struct reject_ap_info * __kf_p2) {
    (wlan_update_mlo_reject_ap_info)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_bsspeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_bsspeer)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_link_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_link_id)(__kf_p0);
}

struct wlan_mlo_dev_context * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_mlo_dev_ctx(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_mlo_dev_ctx)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_rsno_gen_supported(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_rsno_gen_supported)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_clear(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_cap_clear)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_cap_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_cap_set(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (wlan_vdev_mlme_cap_set)(__kf_p0, __kf_p1);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_bss_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_bss_chan)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_current_non_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t * __kf_p1) {
    (wlan_vdev_mlme_get_current_non_srg_pd_threshold)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_current_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t * __kf_p1) {
    (wlan_vdev_mlme_get_current_srg_pd_threshold)(__kf_p0, __kf_p1);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_he_spr_enabled)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_linkaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_linkaddr)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_non_srg_pd_offset)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_pd_threshold_present(struct wlan_objmgr_vdev * __kf_p0, bool * __kf_p1) {
    (wlan_vdev_mlme_get_pd_threshold_present)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_sr_ctrl)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    (wlan_vdev_mlme_get_srg_pd_offset)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_ssid(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    return (wlan_vdev_mlme_get_ssid)(__kf_p0, __kf_p1, __kf_p2);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_state)(__kf_p0);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_substate(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_substate)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_ap(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_ap)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_sap_go_move_before_sta(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_sap_go_move_before_sta)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_current_non_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t __kf_p1) {
    (wlan_vdev_mlme_set_current_non_srg_pd_threshold)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_current_srg_pd_threshold(struct wlan_objmgr_vdev * __kf_p0, int32_t __kf_p1) {
    (wlan_vdev_mlme_set_current_srg_pd_threshold)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_he_mcs_12_13_map(struct wlan_objmgr_vdev * __kf_p0, uint16_t __kf_p1) {
    (wlan_vdev_mlme_set_he_mcs_12_13_map)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_non_srg_pd_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_nss(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_nss)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sap_go_move_before_sta(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_sap_go_move_before_sta)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_sr_ctrl)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_sr_disable_due_conc(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_sr_disable_due_conc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_bss_color_bit_map(struct wlan_objmgr_vdev * __kf_p0, uint64_t __kf_p1) {
    (wlan_vdev_mlme_set_srg_bss_color_bit_map)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_partial_bssid_bit_map(struct wlan_objmgr_vdev * __kf_p0, uint64_t __kf_p1) {
    (wlan_vdev_mlme_set_srg_partial_bssid_bit_map)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2) {
    (wlan_vdev_mlme_set_srg_pd_offset)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_set_ssid(struct wlan_objmgr_vdev * __kf_p0, const uint8_t * __kf_p1, uint8_t __kf_p2) {
    return (wlan_vdev_mlme_set_ssid)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_obj_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_obj_unlock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_unlock)(__kf_p0);
}

/* TU lim | 180 static-inline wrappers | 0 asm helpers | tracepoints=false */
