/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_tracepoint */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_tracepoint.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_tracepoint_defs.h"

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_generic_ip_pkt(struct sk_buff * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint32_t __kf_p3, uint64_t __kf_p4) {
    (__qdf_trace_dp_rx_generic_ip_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_generic_ip_pkt_enabled(void) {
    return (__qdf_trace_dp_rx_generic_ip_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_pkt(struct sk_buff * __kf_p0, uint16_t __kf_p1, uint64_t __kf_p2) {
    (__qdf_trace_dp_rx_pkt)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_pkt_enabled(void) {
    return (__qdf_trace_dp_rx_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_tcp_pkt(struct sk_buff * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint16_t __kf_p3, uint16_t __kf_p4, uint64_t __kf_p5, uint8_t __kf_p6) {
    (__qdf_trace_dp_rx_tcp_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_tcp_pkt_enabled(void) {
    return (__qdf_trace_dp_rx_tcp_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_udp_pkt(struct sk_buff * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3, uint64_t __kf_p4, uint8_t __kf_p5) {
    (__qdf_trace_dp_rx_udp_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_rx_udp_pkt_enabled(void) {
    return (__qdf_trace_dp_rx_udp_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_generic_ip_pkt(struct sk_buff * __kf_p0, uint8_t __kf_p1, uint16_t __kf_p2, uint32_t __kf_p3, uint64_t __kf_p4) {
    (__qdf_trace_dp_tx_comp_generic_ip_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_generic_ip_pkt_enabled(void) {
    return (__qdf_trace_dp_tx_comp_generic_ip_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_pkt(struct sk_buff * __kf_p0, uint16_t __kf_p1, uint64_t __kf_p2) {
    (__qdf_trace_dp_tx_comp_pkt)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_pkt_enabled(void) {
    return (__qdf_trace_dp_tx_comp_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_tcp_pkt(struct sk_buff * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint16_t __kf_p3, uint16_t __kf_p4, uint64_t __kf_p5, uint8_t __kf_p6) {
    (__qdf_trace_dp_tx_comp_tcp_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_tcp_pkt_enabled(void) {
    return (__qdf_trace_dp_tx_comp_tcp_pkt_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_udp_pkt(struct sk_buff * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3, uint64_t __kf_p4, uint8_t __kf_p5) {
    (__qdf_trace_dp_tx_comp_udp_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1___qdf_trace_dp_tx_comp_udp_pkt_enabled(void) {
    return (__qdf_trace_dp_tx_comp_udp_pkt_enabled)();
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_real_get(void) {
    return (qdf_ktime_real_get)();
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_get_timedelta_us(struct sk_buff * __kf_p0) {
    return (qdf_nbuf_get_timedelta_us)(__kf_p0);
}

/* TU qdf_tracepoint | 18 static-inline wrappers | 0 asm helpers | tracepoints=true */
