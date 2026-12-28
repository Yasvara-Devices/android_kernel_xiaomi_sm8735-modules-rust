/* Auto-generated per-TU Layer-2 Kernel ABI C glue: goodix_ts::goodix_brl_fwupdate */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"

s64 __kabi_wrap_goodix_ts_ktime_to_ms(const ktime_t __kf_p0) {
    return (ktime_to_ms)(__kf_p0);
}

void __kabi_wrap_goodix_ts_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_goodix_ts_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_wrap_goodix_ts_sysfs_remove_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    (sysfs_remove_file)(__kf_p0, __kf_p1);
}

/* TU goodix_brl_fwupdate | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
