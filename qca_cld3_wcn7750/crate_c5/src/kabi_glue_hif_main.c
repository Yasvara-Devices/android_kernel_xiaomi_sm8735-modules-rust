/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::hif_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targcfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/targaddrs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/uapi/linux/a_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/mp_dev.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hang_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_tracepoint.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_desc_history_log_register(void) {
    (hif_desc_history_log_register)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_desc_history_log_unregister(void) {
    (hif_desc_history_log_unregister)();
}

void * __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_ce_handle(struct hif_opaque_softc * __kf_p0, int __kf_p1) {
    return (hif_get_ce_handle)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_log_timestamp(void) {
    return (hif_get_log_timestamp)();
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_num_active_oom_work(struct hif_softc * __kf_p0) {
    return (hif_get_num_active_oom_work)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_num_active_tasklets(struct hif_softc * __kf_p0) {
    return (hif_get_num_active_tasklets)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_irq_set_affinity_hint(int __kf_p0, qdf_cpu_mask * __kf_p1) {
    return (hif_irq_set_affinity_hint)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_hif_is_ut_suspended(struct hif_softc * __kf_p0) {
    return (hif_is_ut_suspended)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_timer_start(struct hif_opaque_softc * __kf_p0) {
    (hif_latency_detect_timer_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_latency_detect_timer_stop(struct hif_opaque_softc * __kf_p0) {
    (hif_latency_detect_timer_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_set_enable_detection(struct hif_opaque_softc * __kf_p0, bool __kf_p1) {
    (hif_set_enable_detection)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_set_event_hist_mask(struct hif_opaque_softc * __kf_p0) {
    (hif_set_event_hist_mask)(__kf_p0);
}

struct hif_opaque_softc * __kabi_wrap_qca_cld3_wcn7750_c5_hif_softc_to_hif_opaque_softc(struct hif_softc * __kf_p0) {
    return (hif_softc_to_hif_opaque_softc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_system_pm_set_state_on(struct hif_opaque_softc * __kf_p0) {
    (hif_system_pm_set_state_on)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_uninit_rri_on_ddr(struct hif_softc * __kf_p0) {
    (hif_uninit_rri_on_ddr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_get_hw_info(struct hif_softc * __kf_p0) {
    (hif_usb_get_hw_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_ramdump_handler(struct hif_opaque_softc * __kf_p0) {
    (hif_usb_ramdump_handler)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_ut_fw_resume(struct hif_softc * __kf_p0) {
    return (hif_ut_fw_resume)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_hif_ut_suspend_init(struct hif_softc * __kf_p0) {
    (hif_ut_suspend_init)(__kf_p0);
}

u32 __kabi_wrap_qca_cld3_wcn7750_c5_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_iowrite32(u32 __kf_p0, volatile void * __kf_p1) {
    (iowrite32)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_set_dma_coherent_mask(struct device * __kf_p0, uint8_t __kf_p1) {
    return (qdf_set_dma_coherent_mask)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_walt_get_cpus_taken_supported(void) {
    return (qdf_walt_get_cpus_taken_supported)();
}

/* TU hif_main | 23 static-inline wrappers | 0 asm helpers | tracepoints=false */
