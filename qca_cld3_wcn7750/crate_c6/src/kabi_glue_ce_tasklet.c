/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::ce_tasklet */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pci.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/regtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_tasklet.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_tasklet_latency_record_exec(struct hif_softc * __kf_p0, int __kf_p1) {
    (hif_tasklet_latency_record_exec)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_tasklet_latency_record_sched(struct hif_softc * __kf_p0, int __kf_p1) {
    (hif_tasklet_latency_record_sched)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_hif_ut_fw_resume(struct hif_softc * __kf_p0) {
    return (hif_ut_fw_resume)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_cancel_work(qdf_work_t * __kf_p0) {
    return (qdf_cancel_work)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_cpu(void) {
    return (qdf_get_cpu)();
}

void __kabi_wrap_qca_cld3_wcn7750_c6_tasklet_hi_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_hi_schedule)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_tasklet_schedule(struct tasklet_struct * __kf_p0) {
    (tasklet_schedule)(__kf_p0);
}

/* TU ce_tasklet | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
