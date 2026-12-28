/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_lapb_flow */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_lapb_flow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"

int __kabi_wrap_qca_cld3_wcn7750_c5_dp_hal_srng_try_access_start(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1, uint32_t __kf_p2) {
    return (dp_hal_srng_try_access_start)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_app_ind_default_dscp_by_id(uint8_t __kf_p0, uint8_t * __kf_p1) {
    return (dp_svc_get_app_ind_default_dscp_by_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_app_ind_special_dscp_by_id(uint8_t __kf_p0, uint8_t * __kf_p1) {
    return (dp_svc_get_app_ind_special_dscp_by_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_svc_get_buffer_latency_tolerance_by_id(uint8_t __kf_p0, uint32_t * __kf_p1) {
    return (dp_svc_get_buffer_latency_tolerance_by_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_access_end(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_access_end_reap(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end_reap)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_inc_flush_cnt(hal_ring_handle_t __kf_p0) {
    (hal_srng_inc_flush_cnt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hal_srng_set_event(hal_ring_handle_t __kf_p0, int __kf_p1) {
    (hal_srng_set_event)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_callback_running(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_callback_running)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_cancel(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_cancel)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_forward(qdf_hrtimer_data_t * __kf_p0, qdf_ktime_t __kf_p1, qdf_ktime_t __kf_p2) {
    return (qdf_hrtimer_forward)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_get_remaining(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_get_remaining)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_init(qdf_hrtimer_data_t * __kf_p0, enum qdf_hrtimer_restart_status (*__kf_p1)(struct __qdf_hrtimer_data_internal_t *), enum qdf_clock_id __kf_p2, enum qdf_hrtimer_mode __kf_p3, enum qdf_context_mode __kf_p4) {
    (qdf_hrtimer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_is_queued(qdf_hrtimer_data_t * __kf_p0) {
    return (qdf_hrtimer_is_queued)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_kill(__qdf_hrtimer_data_t * __kf_p0) {
    (qdf_hrtimer_kill)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_hrtimer_start(qdf_hrtimer_data_t * __kf_p0, qdf_ktime_t __kf_p1, enum qdf_hrtimer_mode __kf_p2) {
    (qdf_hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_ktime_get(void) {
    return (qdf_ktime_get)();
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_ktime_to_ms(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_ms)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_tx_ip_cksum(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_set_tx_ip_cksum)(__kf_p0);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_ms_to_ktime(uint64_t __kf_p0) {
    return (qdf_time_ms_to_ktime)(__kf_p0);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_time_ns_to_ktime(uint64_t __kf_p0) {
    return (qdf_time_ns_to_ktime)(__kf_p0);
}

/* TU wlan_dp_lapb_flow | 21 static-inline wrappers | 0 asm helpers | tracepoints=false */
