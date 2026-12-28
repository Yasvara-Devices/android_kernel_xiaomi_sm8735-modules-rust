/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_rx_fst */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_rx_flow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_rx_thread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_txrx_fisa_config(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1, enum cdp_fisa_config_id __kf_p2, union cdp_fisa_config * __kf_p3) {
    return (cdp_txrx_fisa_config)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_alloc_high_prior_ordered_workqueue(char * __kf_p0) {
    return (qdf_alloc_high_prior_ordered_workqueue)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_cancel_work(qdf_work_t * __kf_p0) {
    return (qdf_cancel_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_destroy_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_destroy_workqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_flush_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_flush_workqueue)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_rx_fst | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
