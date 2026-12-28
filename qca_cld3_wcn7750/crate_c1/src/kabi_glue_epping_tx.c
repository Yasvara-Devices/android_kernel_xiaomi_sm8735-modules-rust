/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::epping_tx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wni_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_internal.h"

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_copy(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_copy)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_data(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_len)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_add(qdf_nbuf_queue_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_queue_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_queue_insert_head(qdf_nbuf_queue_t * __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_queue_insert_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_nbuf_tx_free(qdf_nbuf_t __kf_p0, int __kf_p1) {
    (qdf_nbuf_tx_free)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_qdf_timer_mod(qdf_timer_t * __kf_p0, int __kf_p1) {
    return (qdf_timer_mod)(__kf_p0, __kf_p1);
}

/* TU epping_tx | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
