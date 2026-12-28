/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_wq_mem */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"

void __kabi_wrap_rmnet_shs_get_page(struct page * __kf_p0) {
    (get_page)(__kf_p0);
}

bool __kabi_wrap_rmnet_shs_gid_valid(kgid_t __kf_p0) {
    return (gid_valid)(__kf_p0);
}

kgid_t __kabi_wrap_rmnet_shs_make_kgid(struct user_namespace * __kf_p0, gid_t __kf_p1) {
    return (make_kgid)(__kf_p0, __kf_p1);
}

kuid_t __kabi_wrap_rmnet_shs_make_kuid(struct user_namespace * __kf_p0, uid_t __kf_p1) {
    return (make_kuid)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_shs_refcount_dec(refcount_t * __kf_p0) {
    (refcount_dec)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_refcount_inc(refcount_t * __kf_p0) {
    (refcount_inc)(__kf_p0);
}

unsigned int __kabi_wrap_rmnet_shs_refcount_read(const refcount_t * __kf_p0) {
    return (refcount_read)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_refcount_set(refcount_t * __kf_p0, int __kf_p1) {
    (refcount_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_rmnet_shs_uid_valid(kuid_t __kf_p0) {
    return (uid_valid)(__kf_p0);
}

phys_addr_t __kabi_wrap_rmnet_shs_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_vm_flags_set(struct vm_area_struct * __kf_p0, vm_flags_t __kf_p1) {
    (vm_flags_set)(__kf_p0, __kf_p1);
}

/* TU rmnet_shs_wq_mem | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
