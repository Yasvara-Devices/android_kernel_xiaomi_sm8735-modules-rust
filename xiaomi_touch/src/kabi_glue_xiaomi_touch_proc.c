/* Auto-generated per-TU Layer-2 Kernel ABI C glue: xiaomi_touch::xiaomi_touch_proc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/xiaomi/xiaomi_touch.h"

unsigned long __kabi_wrap_xiaomi_touch_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_xiaomi_touch_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

struct user_namespace * __kabi_wrap_xiaomi_touch_current_user_ns(void) {
    return (current_user_ns)();
}

bool __kabi_wrap_xiaomi_touch_gid_valid(kgid_t __kf_p0) {
    return (gid_valid)(__kf_p0);
}

kgid_t __kabi_wrap_xiaomi_touch_make_kgid(struct user_namespace * __kf_p0, gid_t __kf_p1) {
    return (make_kgid)(__kf_p0, __kf_p1);
}

kuid_t __kabi_wrap_xiaomi_touch_make_kuid(struct user_namespace * __kf_p0, uid_t __kf_p1) {
    return (make_kuid)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_xiaomi_touch_pde_data(const struct inode * __kf_p0) {
    return (pde_data)(__kf_p0);
}

bool __kabi_wrap_xiaomi_touch_uid_valid(kuid_t __kf_p0) {
    return (uid_valid)(__kf_p0);
}

/* TU xiaomi_touch_proc | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
