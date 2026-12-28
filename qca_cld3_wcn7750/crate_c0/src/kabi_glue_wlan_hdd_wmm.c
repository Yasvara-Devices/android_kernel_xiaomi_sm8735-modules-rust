/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_wmm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/etherdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_vlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/fw_offload/inc/os_if_fwol.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ether.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_softap_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_transitioning(void) {
    return (cds_is_driver_transitioning)();
}

struct ipv6hdr * __kabi_wrap_qca_cld3_wcn7750_c0_ipv6_hdr(const struct sk_buff * __kf_p0) {
    return (ipv6_hdr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_os_if_fwol_send_dscp_up_map_to_fw(struct wlan_objmgr_vdev * __kf_p0, uint32_t * __kf_p1) {
    return (os_if_fwol_send_dscp_up_map_to_fw)(__kf_p0, __kf_p1);
}

enum sme_qos_wmmuptype __kabi_wrap_qca_cld3_wcn7750_c0_qca_wlan_ac_to_sme_qos(u8 __kf_p0) {
    return (qca_wlan_ac_to_sme_qos)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_get_icmpv6_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_icmpv6_subtype)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_icmpv6_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_icmpv6_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_arp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_arp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_eapol_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_eapol_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_udp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_udp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv4_v6_pure_tcp_ack(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_v6_pure_tcp_ack)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv6_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_is_ipv6_udp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_udp_pkt)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c0_reciprocal_scale(u32 __kf_p0, u32 __kf_p1) {
    return (reciprocal_scale)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_sk_fullsock(const struct sock * __kf_p0) {
    return (sk_fullsock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_sk_tx_queue_set(struct sock * __kf_p0, int __kf_p1) {
    (sk_tx_queue_set)(__kf_p0, __kf_p1);
}

__u32 __kabi_wrap_qca_cld3_wcn7750_c0_skb_get_hash(struct sk_buff * __kf_p0) {
    return (skb_get_hash)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_inactivity_interval(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    (ucfg_mlme_get_inactivity_interval)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_is_ts_burst_size_enable(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    (ucfg_mlme_get_is_ts_burst_size_enable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_tl_delayed_trgr_frm_int(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    (ucfg_mlme_get_tl_delayed_trgr_frm_int)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_ts_info_ack_policy(struct wlan_objmgr_psoc * __kf_p0, enum mlme_ts_info_ack_policy * __kf_p1) {
    (ucfg_mlme_get_ts_info_ack_policy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_be(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_dir_ac_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_bk(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_dir_ac_bk)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_vi(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_dir_ac_vi)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_dir_ac_vo(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_dir_ac_vo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_be(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_mean_data_rate_ac_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_bk(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_mean_data_rate_ac_bk)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_vi(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_mean_data_rate_ac_vi)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_mean_data_rate_ac_vo(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_mean_data_rate_ac_vo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_be(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_min_phy_rate_ac_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_bk(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_min_phy_rate_ac_bk)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_vi(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_min_phy_rate_ac_vi)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_min_phy_rate_ac_vo(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_min_phy_rate_ac_vo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_be(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_nom_msdu_size_ac_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_bk(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_nom_msdu_size_ac_bk)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_vi(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_nom_msdu_size_ac_vi)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_nom_msdu_size_ac_vo(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_nom_msdu_size_ac_vo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_be(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_sba_ac_be)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_bk(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_sba_ac_bk)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_vi(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_sba_ac_vi)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_sba_ac_vo(struct wlan_objmgr_psoc * __kf_p0, uint16_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_sba_ac_vo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_be_srv_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_be_srv_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_be_sus_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_be_sus_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_bk_srv_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_bk_srv_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_bk_sus_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_bk_sus_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_mask(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_mask)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vi_srv_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_vi_srv_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vi_sus_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_vi_sus_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vo_srv_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_vo_srv_intv)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_get_wmm_uapsd_vo_sus_intv(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_wmm_uapsd_vo_sus_intv)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_wmm | 53 static-inline wrappers | 0 asm helpers | tracepoints=false */
