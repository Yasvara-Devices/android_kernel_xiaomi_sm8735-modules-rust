/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_rx_desc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_audio_smmu_unmap(struct dp_soc * __kf_p0, qdf_nbuf_t __kf_p1, qdf_size_t __kf_p2) {
    return (dp_audio_smmu_unmap)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_free_dbg_info(struct dp_rx_desc * __kf_p0) {
    (dp_rx_desc_free_dbg_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_desc_inc_in_use_count(struct rx_desc_pool * __kf_p0, uint32_t __kf_p1) {
    (dp_rx_desc_inc_in_use_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_sub(int __kf_p0, qdf_atomic_t * __kf_p1) {
    (qdf_atomic_sub)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_frag_cache_drain(qdf_frag_cache_t * __kf_p0) {
    (qdf_frag_cache_drain)(__kf_p0);
}

/* TU dp_rx_desc | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
