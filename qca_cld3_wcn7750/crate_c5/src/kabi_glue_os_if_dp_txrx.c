/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::os_if_dp_txrx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_lro.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inetdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/ol/inc/ol_defines.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/gro.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_register_rx_offld_flush_cb(ol_txrx_soc_handle __kf_p0, void (*__kf_p1)(void *)) {
    (cdp_register_rx_offld_flush_cb)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_is_broadcast_ether_addr(const u8 * __kf_p0) {
    return (is_broadcast_ether_addr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_is_multicast_ether_addr(const u8 * __kf_p0) {
    return (is_multicast_ether_addr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_local_bh_disable(void) {
    (local_bh_disable)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_local_bh_enable(void) {
    (local_bh_enable)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_lockdep_rtnl_is_held(void) {
    return (lockdep_rtnl_is_held)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_lockdep_tcf_chain_is_locked(struct tcf_chain * __kf_p0) {
    return (lockdep_tcf_chain_is_locked)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_napi_gro_flush(struct napi_struct * __kf_p0, bool __kf_p1) {
    (napi_gro_flush)(__kf_p0, __kf_p1);
}

gro_result_t __kabi_wrap_qca_cld3_wcn7750_c5_napi_gro_receive(struct napi_struct * __kf_p0, struct sk_buff * __kf_p1) {
    return (napi_gro_receive)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_osif_dp_lro_rx(qdf_netdev_t __kf_p0, qdf_nbuf_t __kf_p1) {
    return (osif_dp_lro_rx)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_icmp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_icmp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_icmpv6_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_icmpv6_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_arp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_arp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_eapol_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_eapol_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_wapi_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_wapi_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv6_dhcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_dhcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_eq(const char * __kf_p0, const char * __kf_p1) {
    return (qdf_str_eq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_skb_set_hash(struct sk_buff * __kf_p0, __u32 __kf_p1, enum pkt_hash_types __kf_p2) {
    (skb_set_hash)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU os_if_dp_txrx | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
