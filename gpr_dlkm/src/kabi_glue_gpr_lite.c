/* Auto-generated per-TU Layer-2 Kernel ABI C glue: gpr_dlkm::gpr_lite */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/ipc/gpr-lite.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rpmsg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/snd_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/audio_notifier.h"

void __kabi_wrap_gpr_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_gpr_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_gpr_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_gpr_dlkm_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_gpr_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_gpr_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_gpr_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_gpr_dlkm_idr_init(struct idr * __kf_p0) {
    (idr_init)(__kf_p0);
}

bool __kabi_wrap_gpr_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

int __kabi_wrap_gpr_dlkm_of_driver_match_device(struct device * __kf_p0, const struct device_driver * __kf_p1) {
    return (of_driver_match_device)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gpr_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_gpr_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_gpr_dlkm_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_gpr_dlkm_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

/* TU gpr_lite | 19 static-inline wrappers | 0 asm helpers | tracepoints=false */
