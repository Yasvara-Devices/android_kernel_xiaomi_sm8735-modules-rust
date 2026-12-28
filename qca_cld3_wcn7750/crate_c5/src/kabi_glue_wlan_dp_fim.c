/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_fim */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hashtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_fim.h"

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_ipv4_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_sock_is_ipv4_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_ipv6_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_sock_is_ipv6_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_tcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_sock_is_tcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_sock_is_udp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_sock_is_udp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_time_after(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_after)(__kf_p0, __kf_p1);
}

__u32 __kabi_wrap_qca_cld3_wcn7750_c5_skb_get_hash(struct sk_buff * __kf_p0) {
    return (skb_get_hash)(__kf_p0);
}

/* TU wlan_dp_fim | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
