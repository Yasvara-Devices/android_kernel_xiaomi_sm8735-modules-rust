/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_fpm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_metadata.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_spm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_ether.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_svc.h"

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_peer_id(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_get_peer_id)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_fim_parse_skb_flow_info(struct sk_buff * __kf_p0, struct flow_info * __kf_p1) {
    (dp_fim_parse_skb_flow_info)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_dec_policy_ref_cnt_by_id(uint8_t __kf_p0) {
    return (dp_svc_dec_policy_ref_cnt_by_id)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_inc_policy_ref_cnt_by_id(uint8_t __kf_p0) {
    return (dp_svc_inc_policy_ref_cnt_by_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hlist_add_head_rcu(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hlist_del_rcu(struct hlist_node * __kf_p0) {
    (hlist_del_rcu)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_call_rcu(__qdf_rcu_head_t * __kf_p0, void (*__kf_p1)(struct callback_head *)) {
    (qdf_call_rcu)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_dhcp_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv4_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv6_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv6_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_valid_fullsock(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_sock_is_valid_fullsock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_rcu_read_lock_bh(void) {
    (qdf_rcu_read_lock_bh)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_rcu_read_unlock_bh(void) {
    (qdf_rcu_read_unlock_bh)();
}

raw_spinlock_t * __kabi_wrap_qca_cld3_wcn7750_c5_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

/* TU wlan_dp_fpm | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
